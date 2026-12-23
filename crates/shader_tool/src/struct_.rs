// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/struct.cc (v5.3.1).

//! Classes: `this`, constructors and methods.

use crate::ast::{ClassDecl, FuncCall, FuncForwardDecl, Preprocessor};
use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor};
use crate::processor_legacy::is_swizzle;
use crate::scope::Scope;
use crate::token::Token;

/// The types whose default value is `type(0)`.
const DEFAULT_ZERO_TYPES: &[&str] = &[
    "bool32_t",
    "float2",
    "packed_float2",
    "float3",
    "packed_float3",
    "float4",
    "packed_float4",
    "float2x2",
    "float2x3",
    "float2x4",
    "float3x2",
    "float3x3",
    "float3x4",
    "float4x2",
    "float4x3",
    "float4x4",
    "int2",
    "int3",
    "packed_int3",
    "int4",
    "uint2",
    "uint3",
    "packed_uint3",
    "uint4",
    "bool2",
    "bool3",
    "bool4",
];

/// The default value of a member, as the legacy compiler writes it.
fn default_value(type_: &str) -> String {
    match type_ {
        "float" => "0.0f".to_owned(),
        "uint" | "uchar" => "0u".to_owned(),
        "int" | "char" => "0".to_owned(),
        "bool" => "false".to_owned(),
        _ if DEFAULT_ZERO_TYPES.contains(&type_) => format!("{type_}(0)"),
        _ => format!("{type_}{{}}"),
    }
}

/// The type of a function's argument, for `lower_structured_bindings`; empty if there is none of that name.
fn argument_type(args: Scope<'_>, arg_name: &str) -> String {
    let mut return_type = String::new();
    args.foreach_scope(ScopeType::FunctionArg, |arg| {
        let name = arg.back();
        // No array support for now.
        if name != ']' && name.str() == arg_name {
            let type_ = if name.prev() == '&' { name.prev_n(2) } else { name.prev() };
            return_type = type_.str().to_owned();
        }
    });
    return_type
}

/// The type a function's variable was defined with before `symbol`; empty if none is visible.
fn local_symbol_type(fn_body: Scope<'_>, symbol: Token<'_>) -> String {
    let mut return_type = String::new();
    fn_body.foreach_token(TokenType::Word, |tok| {
        if tok.str() != symbol.str() || tok.index >= symbol.index {
            return;
        }
        // Check if it is in a visible scope.
        let tok_scope = tok.scope();
        if tok_scope != symbol.scope() && !tok_scope.contains(symbol.scope()) {
            return;
        }
        // Check if it is a definition.
        // TODO(fclem): Comma declaration.
        let is_reference = tok.prev() == TokenType::Ampersand;
        let is_definition = if is_reference {
            tok.next() == '=' && tok.prev_n(2) == TokenType::Word
        } else {
            tok.prev() == TokenType::Word
        };
        if is_definition {
            return_type = tok.prev_n(if is_reference { 2 } else { 1 }).str().to_owned();
        }
    });
    return_type
}

impl SourceProcessor {
    /// `lower_classes`: `class` -> `struct`
    pub(crate) fn lower_classes(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_token(TokenType::Class, |token| {
            if token.prev() != TokenType::Enum {
                parser.replace(token, "struct ");
            }
        });
    }

    /// `lint_constructors`: search for constructor definition in active code. These are not supported.
    pub(crate) fn lint_constructors(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_struct(|_, _, struct_name, struct_scope| {
            struct_scope.foreach_match("A(..)", |t| {
                if t[0].scope() == struct_scope && t[0].str() == struct_name.str() {
                    self.report_error(t[0], "Constructors are not supported.");
                }
            });
        });
    }

    /// `lint_forward_declared_structs`: forward declaration of types are not supported and makes no sense in a shader
    /// program where there is no pointers.
    pub(crate) fn lint_forward_declared_structs(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_match("sA;", |t| {
            if t[0].scope().type_() == ScopeType::Global {
                self.report_error(t[0], "Forward declaration of types are not supported.");
            }
        });
    }

    /// `lower_default_constructors`: create default initializer (empty brace) for all classes.
    pub(crate) fn lower_default_constructors(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_struct(|_, attributes, struct_name, body| {
            // Don't do host shared structures.
            if attributes.is_valid() {
                return;
            }

            let mut decl_count = 0;
            let mut decl = String::new();
            body.foreach_declaration(|_, _, type_, _, name, array, _| {
                let name = name.str();
                let value = default_value(type_.str());
                if array.is_valid() {
                    let array_len = self.static_array_size(array, 0);
                    if array_len == 0 {
                        decl += &format!("for(int i=0;i < {};i++){{r.{name}[i]={value};}}", array.str_exclusive());
                    } else {
                        for i in 0..array_len {
                            decl += &format!("r.{name}[{i}]={value};");
                        }
                    }
                } else {
                    // Assigning members one by one as the foreach decl iterator can be out of order.
                    decl += &format!("r.{name}={value};");
                }
                decl_count += 1;
            });

            if decl_count == 0 {
                // Empty struct will have a padding int.
                decl += "r._pad=0;";
            }

            let name = struct_name.str();
            parser.insert_after(
                body.front().str_index_last_no_whitespace(),
                &format!("static {name} ctor_() {{{name} r;{decl}return r;}}"),
            );
        });
    }

    /// `lower_implicit_member`: make all members of a class to be referenced using `this->`.
    pub(crate) fn lower_implicit_member(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_struct(|_, _, _, body| {
            let mut members: Vec<&str> = Vec::new();
            let mut methods: Vec<&str> = Vec::new();

            body.foreach_declaration(|_, _, type_, _, name, _, _| {
                // Do not match legacy infos in order to allow resource getter to work.
                if name.scope() == body && type_.str() != "ShaderCreateInfo" {
                    members.push(name.str());
                }
            });

            body.foreach_function(|is_static, _, fn_name, fn_args, _, fn_body| {
                if is_static {
                    return;
                }
                for scope in [fn_args, fn_body] {
                    for pattern in ["AA", "&A"] {
                        scope.foreach_match(pattern, |toks| {
                            if members.contains(&toks[1].str()) {
                                self.report_error(toks[1], "Class member shadowing.");
                            }
                        });
                    }
                }
                methods.push(fn_name.str());
            });

            body.foreach_function(|is_static, _, _, _, _, fn_body| {
                if is_static {
                    return;
                }
                fn_body.foreach_token(TokenType::Word, |tok| {
                    let prev = tok.prev();
                    let prev_prev = prev.prev();
                    if (prev_prev == '-' && prev == '>')
                        || prev == TokenType::Dot
                        // Reject namespace qualified symbols.
                        || (prev == TokenType::Colon && prev_prev == TokenType::Colon)
                    {
                        return;
                    }
                    let mut is_method = tok.next() == '(';
                    if tok.next() == '<' && !tok.next().followed_by_whitespace() {
                        // Might be templated method call.
                        is_method = tok.next().scope().back().next() == '(';
                    }
                    if (if is_method { &methods } else { &members }).contains(&tok.str()) {
                        parser.insert_before(tok, "this->");
                    }
                });
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_method_definitions`: move all method definition outside of struct definition blocks.
    pub(crate) fn lower_method_definitions(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        self.lower_this_keyword(parser);
        parser.apply_mutations()?;

        parser.global_scope().foreach_match("sA:", |toks| {
            self.report_error(toks[2], "class inheritance is not supported");
        });

        parser.global_scope().foreach_match("cAA(..)c?{..}", |toks| {
            if toks[0].prev() == TokenType::Const {
                self.report_error(
                    toks[0],
                    "function return type is marked `const` but it makes no sense for values and returning reference \
                     is not supported",
                );
            }
        });

        // Add `this` parameter and fold static keywords into function name.
        parser.global_scope().foreach_struct(|struct_tok, _, struct_name, struct_scope| {
            let struct_name = struct_name.str();
            let attributes = struct_tok.prev().scope();
            let is_resource_table =
                attributes.type_() == ScopeType::Subscript && attributes.str() == "[[resource_table]]";
            if is_resource_table {
                parser.replace(attributes, "");
            }

            struct_scope.foreach_function(|is_static, fn_type, fn_name, fn_args, is_const, _| {
                if fn_name.str().starts_with('_') {
                    self.report_error(fn_name, "function name starting with an underscore are reserved");
                }

                if is_static {
                    parser.replace(fn_name, &format!("{struct_name}{}{}", Self::NAMESPACE_SEPARATOR, fn_name.str()));
                    // WORKAROUND: Erase the static keyword as it conflicts with the wrapper class
                    // member accesses MSL.
                    parser.erase(fn_type.prev());
                    return;
                }

                let suffix = if fn_args.token_count() == 2 { "" } else { ", " };
                let prefix = if is_resource_table { "[[resource_table]] " } else { "" };

                // Add a prefix to all member functions.
                parser.insert_before(fn_name, Self::METHOD_CALL_PREFIX);

                if is_const {
                    parser.erase(fn_args.back().next());
                }
                let this = if is_const && !is_resource_table {
                    format!("{prefix}const {struct_name} this_{suffix}")
                } else {
                    format!("{prefix}{struct_name} &this_{suffix}")
                };
                parser.insert_after(fn_args.front(), &this);

                if is_swizzle(fn_name.str()) {
                    self.report_error(fn_name, "Method name matching swizzles accessor are forbidden.");
                }
            });
        });
        parser.apply_mutations()?;

        // Copy method functions outside of struct scope.
        parser.global_scope().foreach_struct(|_, _, _, struct_scope| {
            let struct_end = struct_scope.back().next();

            let mut method_len = 0;
            struct_scope.foreach_function(|_, _, _, _, _, _| method_len += 1);
            if method_len == 0 {
                // Avoid unnecessary preprocessor directives.
                return;
            }

            // Add prototypes to allow arbitrary order of definition inside a class.
            // Can be skipped if there is only one method.
            if method_len > 1 {
                // First output prototypes. Not needed on metal because of wrapper class.
                parser.insert_after(struct_end, "\n#ifndef GPU_METAL\n");
                struct_scope.foreach_function(|is_static, fn_type, _, fn_args, _, _| {
                    let fn_start = if is_static { fn_type.prev() } else { fn_type };
                    // The original parses the prototype too, and changes nothing in it.
                    let proto_str = parser.substr_range_inclusive(fn_start, fn_args.back());
                    parser.insert_after(struct_end, &format!("{};\n", Self::strip_whitespace(&proto_str)));
                });
                parser.insert_after(struct_end, "#endif\n");
            }

            struct_scope.foreach_function(|is_static, fn_type, _, _, _, fn_body| {
                let fn_start = if is_static { fn_type.prev() } else { fn_type };
                let fn_str = parser.substr_range_inclusive(fn_start, fn_body.back());

                parser.erase((fn_start, fn_body.back()));
                parser.insert_line_number(struct_end, fn_start.line_number(), "");
                parser.insert_after(struct_end, &format!("{}{fn_str}\n", " ".repeat(fn_start.char_number())));
            });

            parser.insert_line_number(struct_end, struct_end.line_number_at_end(), "");
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `get_function_return_type` of `lower_structured_bindings`.
    fn function_return_type(parser: &Parser<'_>, fn_name: &str) -> String {
        let mut return_type = String::new();
        parser.global_scope().foreach_function(|_, type_, name, _, _, _| {
            if name.str() == fn_name {
                return_type = type_.str().to_owned();
            }
        });
        return_type
    }

    /// `get_struct_members` of `lower_structured_bindings`: type and name.
    fn struct_members(&self, parser: &Parser<'_>, struct_name: &str) -> Vec<(String, String)> {
        // Search in symbol table first.
        let metadata_ = self.metadata_.borrow();
        if let Some(symbol) =
            metadata_.symbol_table.iter().find(|symbol| symbol.is_struct && symbol.identifier == struct_name)
        {
            return symbol.members.clone();
        }
        // Search symbols inside this file. This can help find instantiated structs.
        let mut members = Vec::new();
        parser.global_scope().foreach_match("sA{", |t| {
            if t[1].str() == struct_name {
                t.back().scope().foreach_declaration(|_, _, type_, _, name, _, _| {
                    members.push((type_.str().to_owned(), name.str().to_owned()));
                });
            }
        });
        members
    }

    /// `lower_structured_bindings`.
    pub(crate) fn lower_structured_bindings(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|_, _, _, args, _, body| {
            // Unique index per binding to avoid to mess with scopes.
            let mut index = 0;
            body.foreach_match("A[..]=", |t| {
                if t[0].str() != "auto" {
                    return;
                }
                let symbol_name = t.back().next();
                // For now only support expanding form a single function call.
                if symbol_name != TokenType::Word {
                    self.report_error(symbol_name, "Expected either a function call or a single variable");
                    return;
                }

                let is_call = symbol_name.next() == '(';
                let after_symbol = if is_call { symbol_name.next().scope().back().next() } else { symbol_name.next() };
                if after_symbol != ';' {
                    self.report_error(
                        after_symbol,
                        if is_call { "Expected single function call" } else { "Expected single symbol to unpack" },
                    );
                    return;
                }
                let struct_type = if is_call {
                    Self::function_return_type(parser, symbol_name.str())
                } else {
                    let local = local_symbol_type(body, symbol_name);
                    if local.is_empty() { argument_type(args, symbol_name.str()) } else { local }
                };
                if struct_type.is_empty() {
                    self.report_error(
                        symbol_name,
                        if is_call {
                            "Couldn't infer function return type. Can be caused by overload."
                        } else {
                            "Couldn't infer local symbol type."
                        },
                    );
                    return;
                }

                let struct_var = format!("_u{index}");
                parser.replace((t[0], t[4]), &format!("{struct_type} {struct_var}"));

                let struct_members = self.struct_members(parser, &struct_type);
                if struct_members.is_empty() {
                    self.report_error(symbol_name, "Couldn't find type to unpack.");
                    return;
                }

                let mut assignments: Vec<String> = Vec::new();
                t[1].scope().foreach_token(TokenType::Word, |tok| {
                    if let Some((member_type, member_name)) = struct_members.get(assignments.len()) {
                        assignments.push(format!(";{member_type} {}={struct_var}.{member_name}", tok.str()));
                    } else {
                        self.report_error(tok, "Too many parameters in structured binding");
                    }
                });
                if struct_members.len() != assignments.len() {
                    self.report_error(t[4], "Missing parameters in structured binding");
                }

                parser.insert_after(after_symbol.prev(), &assignments.concat());
                index += 1;
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_this_keyword`.
    pub(crate) fn lower_this_keyword(&self, parser: &Parser<'_>) {
        // NOTE: We need to avoid the case of `a * this->b` being replaced as 2 dereferences.

        // `(*this)` -> `(this_)`
        parser.global_scope().foreach_match("*T)", |t| parser.replace((t[0], t[1]), "this_"));
        // `return *this;` -> `return this_;`
        parser.global_scope().foreach_match("*T;", |t| parser.replace((t[0], t[1]), "this_"));
        // `this->` -> `this_.`
        parser.global_scope().foreach_match("T->", |t| parser.replace((t[0], t[2]), "this_."));
    }

    /// `lower_constructors`.
    pub(crate) fn lower_constructors(&self, parser: &Parser<'_>) -> Result<(), ParserException> {
        for call in parser.root().descendants_of_type::<FuncCall>() {
            if call.identifier().str() != "_ctor" {
                continue;
            }
            let comma = call.parameters().child_first().back().next();
            if comma != ',' {
                self.report_error(comma, "Compiler error: expecting comma");
            }
            parser.replace(comma, ")");
            parser.replace(call.back(), " _rotc()");
        }
        self.stop_on_error()
    }

    /// `lower_method_calls`: transform `a.fn(b)` into `fn(a, b)`.
    pub(crate) fn lower_method_calls(&self, parser: &mut Parser<'_>, with_prefix: bool) -> Result<(), ParserException> {
        loop {
            parser.global_scope().foreach_scope(ScopeType::Function, |scope| {
                scope.foreach_match(".A(", |tokens| {
                    let (dot, func, par_open) = (tokens[0], tokens[1], tokens[2]);
                    let end_of_this = dot.prev();
                    let mut start_of_this = end_of_this;
                    loop {
                        if start_of_this == ')' {
                            // Function call. Take argument scope and function name. No recursion.
                            start_of_this = start_of_this.scope().front().prev();
                            break;
                        }
                        if start_of_this == ']' {
                            // Array subscript. Take scope and continue.
                            start_of_this = start_of_this.scope().front().prev();
                            continue;
                        }
                        if start_of_this == TokenType::Word {
                            // Member.
                            if start_of_this.prev() == '.' {
                                start_of_this = start_of_this.prev().prev();
                                // Continue until we find root member.
                                continue;
                            }
                            // End of chain.
                            break;
                        }
                        self.report_error_at(
                            start_of_this.line_number(),
                            start_of_this.char_number(),
                            &start_of_this.line_str(),
                            "lower_method_call parsing error",
                        );
                        break;
                    }
                    let this_str = parser.substr_range_inclusive(start_of_this, end_of_this);
                    let prefix = if with_prefix { Self::METHOD_CALL_PREFIX } else { "" };
                    let separator = if par_open.next() == ')' { "" } else { ", " };
                    // `a.fn(b)` -> `_fn(a, b)`
                    parser.replace_try(
                        (start_of_this, par_open),
                        &format!("{prefix}{}({this_str}{separator}", func.str()),
                    );
                });
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `lower_method_forward_declaration`.
    pub(crate) fn lower_method_forward_declaration(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for directive in parser.root().children_of_type::<Preprocessor>() {
            if !directive.str().starts_with("#pragma member_forward_decl") {
                continue;
            }
            let cls_name = directive.back().str();
            let fwd_decl = FuncForwardDecl::from(directive.next());
            if !fwd_decl.is_valid() {
                self.report_error(
                    directive.front(),
                    "Compiler error: expecting forward declaration after 'pragma member_forward_decl'",
                );
            }
            // Search for declaration.
            let cls_decl =
                parser.root().children_of_type::<ClassDecl>().find(|decl| decl.identifier().str() == cls_name);
            let Some(cls_decl) = cls_decl else {
                self.report_error(
                    fwd_decl.front(),
                    &format!("Compiler error: can't locate class instantiation of '{cls_name}'"),
                );
                continue;
            };
            // Move the forward declaration.
            parser.insert_after(cls_decl.back(), &format!("#ifndef GPU_METAL\n{}\n#endif\n", fwd_decl.str()));
            parser.replace((directive.front(), fwd_decl.back()), "");
        }
        self.stop_on_error()?;
        parser.apply_mutations()?;
        Ok(())
    }
}
