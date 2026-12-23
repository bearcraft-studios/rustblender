// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/namespace.cc (v5.3.1).

//! Namespaces, and the symbols files define for each other, of the legacy compiler.

use std::collections::HashSet;

use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::metadata::{self, TemplateDefinition};
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;

fn get_prefix(mut ns_scope: Scope<'_>) -> String {
    let mut prefix = String::new();
    while ns_scope.type_() == ScopeType::Namespace || ns_scope.type_() == ScopeType::Struct {
        prefix = format!("{}::{prefix}", ns_scope.front().prev().full_symbol_name());
        ns_scope = ns_scope.scope();
    }
    prefix
}

/// What kind of symbol: the flags of `metadata::Symbol`.
#[derive(Clone, Copy, Default)]
struct SymbolKind {
    is_method: bool,
    is_static: bool,
    is_struct: bool,
}

/// `process_symbol`.
fn add_symbol(
    metadata: &mut metadata::Source,
    ns_scope: Scope<'_>,
    name: Token<'_>,
    identifier: &str,
    line: usize,
    kind: SymbolKind,
    members: Vec<(String, String)>,
) {
    if name.scope() != ns_scope {
        return;
    }
    metadata.symbol_table.push(metadata::Symbol {
        identifier: identifier.to_owned(),
        name_space: get_prefix(ns_scope),
        definition_line: line,
        is_method: kind.is_method,
        is_static: kind.is_static,
        is_struct: kind.is_struct,
        members,
    });
}

/// `process_templates`.
fn add_template(
    metadata: &mut metadata::Source,
    parser: &Parser<'_>,
    ns_scope: Scope<'_>,
    t: Token<'_>,
    is_method: bool,
    filepath: &str,
) {
    if t.scope() != ns_scope {
        return;
    }

    if t.next() == '<' {
        if t.next_n(2) == '>' {
            // Template specialization.
            return;
        }
        let symbol = SourceProcessor::parse_template_definition(parser, t, is_method, ns_scope, filepath);
        metadata.template_definitions.push(symbol);
        return;
    }
    // Line number of the instantiation should be the one of the definition.
    // But it is very hard at this point to search for the definition.
    // Instead we consider the instantiation to be at the top of the file.
    // It is unlikely we will have name collision with an instantiated template.
    let line = 0;
    let is_struct = t.next() == TokenType::Struct || t.next() == TokenType::Class;
    let (name, template_args) = if is_struct {
        let name = t.next().next();
        (name, name.next().scope())
    } else {
        let end = t.find_next(TokenType::SemiColon);
        let template_args = end.prev().scope().front().prev().scope();
        (template_args.front().prev(), template_args)
    };
    let resolved_name = name.str().to_owned() + &SourceProcessor::template_arguments_mangle(template_args);
    let kind = SymbolKind { is_method: is_method && !is_struct, is_static: false, is_struct };
    add_symbol(metadata, ns_scope, name, &resolved_name, line, kind, Vec::new());
}

/// `parse_namespace_symbols`.
fn parse_namespace_symbols(parser: &Parser<'_>, ns: Scope<'_>, metadata: &mut metadata::Source, filepath: &str) {
    ns.foreach_scope(ScopeType::Namespace, |ns| parse_namespace_symbols(parser, ns, metadata, filepath));

    ns.foreach_struct(|_, _, struct_name, body| {
        // Parse member.
        let mut members = Vec::new();
        body.foreach_declaration(|_, _, type_, _, name, _, _| {
            members.push((type_.str().to_owned(), name.str().to_owned()));
        });
        let line = struct_name.line_number();
        let kind = SymbolKind { is_struct: true, ..Default::default() };
        add_symbol(metadata, ns, struct_name, struct_name.str(), line, kind, members);
        // Methods.
        body.foreach_function(|is_static, _, name, _, _, _| {
            // For methods, the declaration line is the top of the struct.
            let kind = SymbolKind { is_method: true, is_static, is_struct: false };
            add_symbol(metadata, body, name, name.str(), line, kind, Vec::new());
        });
        // Parse template instantiations.
        body.foreach_token(TokenType::Template, |t| add_template(metadata, parser, body, t, true, filepath));
    });

    ns.foreach_function(|_, _, name, _, _, _| {
        add_symbol(metadata, ns, name, name.str(), name.line_number(), SymbolKind::default(), Vec::new());
    });
    // Parse template instantiations.
    ns.foreach_token(TokenType::Template, |t| add_template(metadata, parser, ns, t, false, filepath));
}

impl SourceProcessor {
    /// `parse_template_definition`.
    pub(crate) fn parse_template_definition(
        parser: &Parser<'_>,
        template_tok: Token<'_>,
        is_method: bool,
        ns_scope: Scope<'_>,
        filepath: &str,
    ) -> TemplateDefinition {
        let def_start = template_tok;
        let template_args = def_start.next().scope();
        // Skip arguments.
        let tok_type = template_args.back().next();

        let body_start = template_tok.find_next(TokenType::BracketOpen);
        let mut def_end = body_start.scope().back();

        let is_struct = tok_type == TokenType::Struct || tok_type == TokenType::Class;
        let name = if is_struct {
            body_start.prev()
        } else {
            let is_const = body_start.prev() == TokenType::Const;
            let fn_args = if is_const { body_start.prev_n(2) } else { body_start.prev() };
            fn_args.scope().front().prev()
        };
        // Capture end semicolon for structs.
        if is_struct {
            def_end = def_end.next();
        }
        TemplateDefinition {
            identifier: name.str().to_owned(),
            name_space: get_prefix(ns_scope),
            definition: parser.substr(def_start, def_end, false).to_owned(),
            filepath: filepath.to_owned(),
            definition_line: tok_type.line_number(),
            is_method,
            is_static: tok_type == TokenType::Static,
            is_struct,
        }
    }

    /// `parse_local_symbols`.
    pub(crate) fn parse_local_symbols(&self, parser: &Parser<'_>) {
        parse_namespace_symbols(parser, parser.global_scope(), &mut self.metadata_.borrow_mut(), self.filepath());
    }

    /// `lower_namespace`, a free function of namespace.cc. `symbols_set` is sorted.
    fn lower_namespace(
        &self,
        ns_prefix: &str,
        scope: Scope<'_>,
        parser: &Parser<'_>,
        symbols_set: &[metadata::Symbol],
    ) {
        let ns_name = scope.front().prev().str();
        let ns_prefix = format!("{ns_prefix}{ns_name}::");

        let mut has_nested_scope = false;
        scope.foreach_scope(ScopeType::Namespace, |scope| {
            self.lower_namespace(&ns_prefix, scope, parser, symbols_set);
            has_nested_scope = true;
        });
        if has_nested_scope {
            // Process iteratively.
            return;
        }

        scope.foreach_token(TokenType::Word, |token| {
            self.lower_namespaced_word(&ns_prefix, ns_name, token, parser, symbols_set);
        });

        // Pipeline declarations.
        // Manually handle them. They are the only use-case of variable defined in global scope.
        scope.foreach_match("AA(A", |toks| {
            if toks[0].scope().type_() != ScopeType::Namespace || !toks[0].str().starts_with("Pipeline") {
                return;
            }
            parser.insert_before(toks[1], &format!("{ns_name}{}", Self::NAMESPACE_SEPARATOR));
        });

        let namespace_tok = scope.front().prev().namespace_start().prev();
        if namespace_tok == TokenType::Namespace {
            parser.erase((namespace_tok, scope.front()));
            parser.erase(scope.back());
        } else {
            self.report_error(namespace_tok, "Expected namespace token.");
        }
    }

    /// One word inside a namespace: if it names a symbol of the namespace, the namespace is put before it.
    fn lower_namespaced_word(
        &self,
        ns_prefix: &str,
        ns_name: &str,
        token: Token<'_>,
        parser: &Parser<'_>,
        symbols_set: &[metadata::Symbol],
    ) {
        // Reject method calls.
        if token.prev() == '.' {
            return;
        }
        let next = token.next();
        // Only process the end token of a namespace qualified identifier.
        if next == ':' {
            return;
        }

        let mut is_pipeline_arg = false;
        if token.scope().type_() == ScopeType::FunctionArg {
            let type_ = token.scope().scope().front().prev_n(2).str();
            is_pipeline_arg = type_ == "PipelineGraphic" || type_ == "PipelineCompute";
        }

        // Special case for pipelines: we need to match the function names but they are arguments.
        // Otherwise only process function calls or types.
        if !is_pipeline_arg
            && next != '<' // Templated type or function.
            && next != '{' // Type definition.
            && next != '&' // Reference definition.
            && next != TokenType::Word // Variable definition.
            && token.scope().type_() != ScopeType::TemplateArg // Template argument.
            && next != '('
        // Function call or reference definition.
        {
            return;
        }

        let is_fn = next == '(' || (next == '<' && next.scope().back().next() == '(');
        // Reject method definition.
        if is_fn && token.scope().type_() == ScopeType::Struct {
            return;
        }

        let mut struct_name = String::new();
        if is_fn {
            // If this is function call inside a struct, this could reference a method.
            // In this case we need to add the struct name during the fully qualified name lookup.
            let struct_scope = token.scope().first_scope_of_type(ScopeType::Struct);
            if struct_scope.is_valid() {
                struct_name = struct_scope.front().prev().full_symbol_name();
            }
        }

        // An `int` in the original, never negative.
        let token_line = token.line_number();

        for symbol in symbols_set {
            if token.str() != symbol.identifier {
                continue;
            }
            // Only expand symbols that are visible inside this namespace.
            let Some(inner_name_space) = symbol.name_space.strip_prefix(ns_prefix) else { continue };
            // Reject symbols declared after the identifier.
            // Note that static method have their definition line at the top of the struct.
            if token_line < symbol.definition_line {
                continue;
            }
            // Symbol as it could be specified from this namespace.
            let symbol_visible = format!("{inner_name_space}{}", symbol.identifier);

            let mut append_struct_ns = false;
            let mut specified_symbol = token.full_symbol_name();
            // First try to match methods.
            if symbol.is_method && !struct_name.is_empty() {
                if !symbol.is_static {
                    continue;
                }
                let is_prev_ns_specifier = token.prev() == ':' && token.prev_n(2) == ':';
                if !is_prev_ns_specifier {
                    // For unspecified symbol, we append the struct namespace to try to match the method
                    // visible symbol.
                    specified_symbol = format!("{struct_name}::{specified_symbol}");
                    append_struct_ns = true;
                }
            }
            if specified_symbol != symbol_visible {
                continue;
            }

            // Only for non-definition.
            if token.prev() != TokenType::Word {
                // WORKAROUND: Since we do not have overload argument type infos, we cannot resolve
                // them like C++ does. Instead, we error on ambiguity and let the user resolve it.
                // Searching for overload in other namespaces, declared before the identifier and visible inside
                // this namespace.
                let is_ambiguous = symbols_set.iter().any(|overload| {
                    overload.name_space != symbol.name_space
                        && overload.identifier == symbol.identifier
                        && token_line >= overload.definition_line
                        && ns_prefix.starts_with(&overload.name_space)
                        && specified_symbol == overload.identifier
                });
                if is_ambiguous {
                    self.report_error(token, "Call to function is ambiguous. Specify namespace to remove ambiguity.");
                }
            }

            // Append current namespace.
            parser.insert_before(token.namespace_start(), &format!("{ns_name}::"));
            if append_struct_ns {
                // Append struct namespace for static methods.
                parser.insert_before(token.namespace_start(), &format!("{struct_name}::"));
            }
            // Only match a symbol once.
            break;
        }
    }

    /// `lower_namespaces`: lower namespaces by adding namespace prefix to all the contained structs and functions.
    pub(crate) fn lower_namespaces(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Expand compound namespaces. Simplify lowering.
        // Example: `namespace A::B {}` > `namespace A { namespace B {} }`
        parser.global_scope().foreach_token(TokenType::Namespace, |t| {
            let mut nesting = 0;
            let mut name = t.next();
            while name.next() == ':' {
                parser.replace((name.next(), name.next().next()), " { namespace ");
                name = name.next().next().next();
                nesting += 1;
            }
            let scope = name.next().scope();
            for _ in 0..nesting {
                parser.insert_before(scope.back(), "}");
            }
        });
        parser.apply_mutations()?;

        // Using an ordered set ordered by namespace make homonym symbols are resolve
        // properly (closest from current namespace).
        let mut symbols_set: Vec<metadata::Symbol> = Vec::new();
        if parser.global_scope().contains_token(TokenType::Namespace) {
            // Deduplicate symbols. Done this way because we want to keep line definition ordering
            // inside the symbols_set.
            let metadata_ = self.metadata_.borrow();
            let mut unique_symbols = HashSet::new();
            for symbol in &metadata_.symbol_table {
                if unique_symbols.insert(format!("{}{}", symbol.name_space, symbol.identifier)) {
                    symbols_set.push(symbol.clone());
                }
            }
            // A stable sort: of two equal ones the first stays, as in a set.
            symbols_set.sort_by(metadata::Symbol::order);
            symbols_set.dedup_by(|b, a| !a.less(b));
        }

        loop {
            // Parse each namespace declaration.
            // Do it iteratively from the deepest namespace to the shallowest.
            parser.global_scope().foreach_scope(ScopeType::Namespace, |scope| {
                self.lower_namespace("", scope, parser, &symbols_set);
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `lower_scope_resolution_operators`.
    pub(crate) fn lower_scope_resolution_operators(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_match_with_preprocessor("::", |tokens| {
            if tokens[0].scope().type_() == ScopeType::Attribute {
                return;
            }
            let prev = tokens[0].prev();
            if prev != TokenType::Word && !(prev == '>' && !prev.followed_by_whitespace()) {
                // Global namespace reference.
                parser.erase((tokens.front(), tokens.back()));
            } else {
                // Specific namespace reference.
                parser.replace((tokens.front(), tokens.back()), Self::NAMESPACE_SEPARATOR);
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }
}
