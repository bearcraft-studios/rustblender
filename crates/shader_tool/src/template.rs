// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/template.cc (v5.3.1).

//! Templates, of the legacy compiler: every instantiation written out under a name that holds its arguments.

use crate::bsl::symbol_scope::msvc_hash_order;
use crate::enums::ScopeType;
use crate::intermediate::{IntermediateForm, ParserException};
use crate::lexit::TokenType;
use crate::metadata::TemplateDefinition;
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;
use crate::token_stream::{LexerFn, ParserFn};
use crate::utils::ErrorHandler;

/// What the two `DefinitionParser` structures read from a template's definition.
struct DefinitionParser {
    /// The name as the definition writes it.
    symbol_name: String,
    /// The definition without `template<...>`.
    decl: String,
    all_template_args_in_function_signature: bool,
    arg_list: Vec<String>,
}

/// `parse_template_definition_args`. `fn_args` is invalid for a structure.
fn parse_template_definition_args(
    arg: Scope<'_>,
    fn_args: Scope<'_>,
    parsed: &mut DefinitionParser,
    error_handler: &ErrorHandler,
) {
    let type_ = arg.front();
    let name = if type_.str() == "enum" { type_.next().next() } else { type_.next() };
    let name_str = name.str();
    parsed.arg_list.push(name_str.to_owned());

    match type_.str() {
        "typename" => {
            let mut found = false;
            // Search argument list for type-names. If type-name matches, the template argument is
            // present inside the function signature.
            for pattern in ["AA", "A&A"] {
                fn_args.foreach_match(pattern, |tokens| found |= tokens[0].str() == name_str);
            }
            parsed.all_template_args_in_function_signature &= found;
        }
        // Values cannot be resolved using type deduction.
        "enum" | "bool" | "int" | "uint" | "char" | "uchar" | "short" | "ushort" => {
            parsed.all_template_args_in_function_signature = false;
        }
        _ => error_handler.report(type_, "Invalid template argument type"),
    }
}

impl DefinitionParser {
    fn new(template_def: &TemplateDefinition, error_handler: &ErrorHandler) -> Result<Self, ParserException> {
        // The original hands these structures a copy of the error handler: an error reported before stops them, one
        // in the definition's arguments is never seen.
        let report_error = error_handler.clone();
        let def_parser =
            IntermediateForm::new(LexerFn::FullLexer, ParserFn::FullParser, &template_def.definition, &report_error)?;
        let template_scope = def_parser.get(1).scope();
        let start = template_scope.back().next();
        let (name, fn_args, end) = if template_def.is_struct {
            let name = start.next();
            (name, Scope::invalid(&def_parser), name.next().scope().back().next())
        } else {
            // Skip attributes
            let after_attr = if start == TokenType::SquareOpen { start.scope().back().next() } else { start };
            let fn_args = after_attr.find_next(TokenType::ParOpen).scope();
            let end = fn_args.back().find_next(TokenType::BracketOpen).scope().back();
            (fn_args.front().prev(), fn_args, end)
        };
        let mut parsed = DefinitionParser {
            symbol_name: name.str().to_owned(),
            decl: def_parser.substr_range_inclusive(start, end),
            all_template_args_in_function_signature: !template_def.is_struct,
            arg_list: Vec::new(),
        };
        template_scope.foreach_scope(ScopeType::TemplateArg, |arg| {
            parse_template_definition_args(arg, fn_args, &mut parsed, &report_error);
        });
        Ok(parsed)
    }
}

/// The part of a path after the last slash.
fn file_name(path: &str) -> &str {
    path.rfind('/').and_then(|slash| path.get(slash + 1..)).unwrap_or(path)
}

impl SourceProcessor {
    /// `template_arguments_mangle`.
    pub(crate) fn template_arguments_mangle(template_args: Scope<'_>) -> String {
        let mut args_concat = String::new();
        template_args.foreach_scope(ScopeType::TemplateArg, |scope| {
            let str_ = if scope.get(1) == '<' {
                scope.get(0).str().to_owned() + &Self::template_arguments_mangle(scope.get(1).scope())
            } else {
                scope.str().to_owned()
            };
            // In order to support negative integer literals. Replace minus sign by underscore.
            args_concat.push('T');
            args_concat += &str_.replace('-', "_");
        });
        args_concat
    }

    /// `template_full_specified_name`.
    fn template_full_specified_name(&self, template_def: &TemplateDefinition) -> Result<String, ParserException> {
        let mut name_parser = self.new_parser()?;
        name_parser.set_str(&format!("{}{}", template_def.name_space, template_def.identifier))?;
        self.lower_scope_resolution_operators(&mut name_parser)?;
        Ok(name_parser.result_get().to_owned())
    }

    /// `lower_template_instantiation`. `method_end`: if method, the end token of the template inside the struct.
    fn lower_template_instantiation(
        &self,
        parser: &Parser<'_>,
        method_end: Token<'_>,
        inst_start: Token<'_>,
        inst_args: Scope<'_>,
        template_def: &TemplateDefinition,
        def_parser: &DefinitionParser,
    ) -> Result<(), ParserException> {
        // Note that we do not use the full path as file identifier. So all names are unique.
        let mut instance_filename = file_name(self.filepath());
        let mut template_filename = file_name(&template_def.filepath);
        // Avoid adding noise in the source file if instance is inside the same file as declaration.
        if instance_filename == template_filename {
            instance_filename = "";
            template_filename = "";
        }

        // Parse template values.
        let mut arg_values: Vec<&str> = Vec::new();
        inst_args.foreach_scope(ScopeType::TemplateArg, |arg| arg_values.push(arg.str()));
        if arg_values.len() != def_parser.arg_list.len() {
            self.report_error(inst_args.front(), "Invalid amount of argument in template instantiation.");
            return Ok(());
        }

        // Specialize template content.
        let instance_content =
            self.template_instance_content(template_def, template_filename, inst_args, &arg_values, def_parser)?;

        let inst_end = inst_start.find_next(TokenType::SemiColon);
        // Method are put back in their classes.
        let insert_at = if template_def.is_method { method_end } else { inst_end };

        // Insert instantiation content. Instance line directive was already added.
        parser.insert_after(insert_at, &instance_content);
        parser.insert_line_number(insert_at, insert_at.line_number_at_end(), instance_filename);
        Ok(())
    }

    /// The part of `lower_template_instantiation` that writes the instance.
    fn template_instance_content(
        &self,
        template_def: &TemplateDefinition,
        template_filename: &str,
        inst_args: Scope<'_>,
        arg_values: &[&str],
        def_parser: &DefinitionParser,
    ) -> Result<String, ParserException> {
        let symbol_name = def_parser.symbol_name.as_str();
        let mut instance_parser = self.new_parser()?;
        instance_parser.set_str(&def_parser.decl)?;
        {
            let parser = &instance_parser;
            let (front, back) = (parser.front(), parser.back());

            // Inject namespace around definition for symbols namespaces resolution.
            if template_def.name_space.is_empty() {
                parser.insert_before(front, "\n");
                parser.insert_after(back, "\n");
            } else {
                // Remove suffix "::".
                let ns_name = template_def.name_space.strip_suffix("::").unwrap_or(&template_def.name_space);

                if template_def.is_method {
                    let (ns_name, struct_name) = ns_name.rsplit_once("::").unwrap_or(("", ns_name));
                    if !ns_name.is_empty() {
                        parser.insert_before(front, &format!("namespace {ns_name} {{"));
                    }
                    parser.insert_before(front, &format!("struct {struct_name} {{\n"));
                    parser.insert_after(back, "\n};");
                    if !ns_name.is_empty() {
                        parser.insert_after(back, "}");
                    }
                    parser.insert_after(back, "\n");
                } else {
                    parser.insert_before(front, &format!("namespace {ns_name} {{\n"));
                    parser.insert_after(back, "\n}\n");
                }
            }
            // Insert line directive. Important for symbol namespace resolution and error logging.
            // Not using insert_line_number because it uses insert_after.
            let mut line_str = format!("\n#line {}", template_def.definition_line);
            if !template_filename.is_empty() {
                line_str += &format!(" \"{template_filename}\"");
            }
            parser.insert_before(front, &(line_str + "\n"));

            let mangled_args = Self::template_arguments_mangle(inst_args);

            parser.global_scope().foreach_token(TokenType::Word, |word| {
                let token_str = word.str();
                // Replace each parameter appearance inside the instance.
                for (name, value) in def_parser.arg_list.iter().zip(arg_values) {
                    if token_str == name {
                        parser.replace_keep_whitespace(word, value);
                    }
                }
                // Append template args after unspecified struct typename references.
                // `A func(A<T> b) {}` > `A<T> func(A<T> b) {}`.
                if template_def.is_struct && word.next() != TokenType::AngleOpen && token_str == symbol_name {
                    parser.insert_after(word.str_index_last_no_whitespace(), &mangled_args);
                }
            });

            // Position of symbol name declaration. Not found, the original counts from the byte before the text.
            let symbol_name_pos = parser.str().find(&format!(" {symbol_name}")).unwrap_or(usize::MAX);

            // Append template args after function name if needed. This is required by BSL specification.
            // `void func() {}` > `void func<a, 1>() {}`.
            if !template_def.is_struct && !def_parser.all_template_args_in_function_signature {
                parser.insert_after(symbol_name_pos.wrapping_add(symbol_name.len()), &mangled_args);
            }
            // Append namespace to symbol name because the appended mangled arguments (above) make
            // namespace resolution impossible. Methods do not need it because they are instantiated inside
            // their struct. They will get the correct namespace prefix (if they are static) later on.
            if !template_def.is_method {
                parser.insert_after(symbol_name_pos, &template_def.name_space);
            }
        }
        instance_parser.apply_mutations()?;

        self.lower_pre_template(&mut instance_parser)?;

        // Paste template content in place of instantiation.
        let instance_content = instance_parser.result_get();
        // Remove added first line from the injected namespace.
        let mut content = instance_content.split_once('\n').map_or(instance_content, |(_, rest)| rest);
        if template_def.is_method {
            // Remove added last line from the injected struct + namespace.
            let line_break =
                content.len().checked_sub(1).and_then(|end| content.get(..end)).and_then(|text| text.rfind('\n'));
            content = line_break.and_then(|line_break| content.get(..=line_break)).unwrap_or("");
        }
        Ok(content.to_owned())
    }

    /// `lower_template_dependent_names`.
    pub(crate) fn lower_template_dependent_names(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_match("tA<..>", |toks| {
            let prev = toks[0].prev();
            if prev == '.' || (prev.prev() == '-' && prev == '>') {
                parser.erase(toks[0]);
            }
        });
    }

    /// `lower_pre_template`: the steps that templates need done before them, on the file and on every instance.
    pub(crate) fn lower_pre_template(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Lower noop attributes after linting them.
        self.lower_noop_attributes(parser)?;
        // Lint and remove C++ accessor templates before lowering template.
        self.lower_srt_accessor_templates(parser)?;
        self.lower_union_accessor_templates(parser)?;
        // Lower namespaces.
        self.lower_using(parser)?;
        self.lower_namespaces(parser)?;
        self.lower_scope_resolution_operators(parser)?;

        self.lower_template_calls(parser)?;
        self.lower_template_specialization(parser)
    }

    /// Writes template arguments as a part of the name before them.
    fn mangle_in_place(parser: &Parser<'_>, template_args: Scope<'_>) {
        parser.replace_keep_whitespace(template_args, &Self::template_arguments_mangle(template_args));
    }

    /// `lower_template_calls`: mangle template parameter into the symbol name.
    fn lower_template_calls(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Process templated function calls first to avoid matching them later.
        parser.global_scope().foreach_match("A<..>(..)", |tokens| {
            tokens[1].scope().foreach_match("A<..>", |tokens| Self::mangle_in_place(parser, tokens[1].scope()));
        });
        // Likewise, process templated struct method definitions.
        parser.global_scope().foreach_match("A<..>A<", |tokens| Self::mangle_in_place(parser, tokens[1].scope()));
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_template_specialization`.
    fn lower_template_specialization(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for pattern in ["t<>AA<", "t<>sA<..>"] {
            parser.global_scope().foreach_match(pattern, |tokens| {
                let specialization_start = tokens[0];
                parser.erase((specialization_start, specialization_start.next().next()));
                Self::mangle_in_place(parser, tokens[5].scope());
            });
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `process_template_struct` and `process_template_function`: replaces the instantiations of a template.
    fn process_template(
        &self,
        template_def: &TemplateDefinition,
        parser: &Parser<'_>,
        method_end: Token<'_>,
    ) -> Result<(), ParserException> {
        // Only parse if there is an instantiation.
        let mut def_parser: Option<DefinitionParser> = None;
        // Since we already lowered the namespaces in main parser, we need to search for the namespace
        // resolved symbol name.
        let full_specified_name = self.template_full_specified_name(template_def)?;
        // Replace instantiations.
        let mut result = Ok(());
        let pattern = if template_def.is_struct { "tsA<" } else { "tAA<" };
        parser.global_scope().foreach_match(pattern, |tokens| {
            if result.is_err() || full_specified_name != tokens[2].str() {
                return;
            }
            result = (|| {
                let def_parser = match &mut def_parser {
                    Some(def_parser) => def_parser,
                    none => none.insert(DefinitionParser::new(template_def, &self.error_handler)?),
                };
                self.lower_template_instantiation(
                    parser,
                    method_end,
                    tokens[0],
                    tokens[3].scope(),
                    template_def,
                    def_parser,
                )
            })();
        });
        result
    }

    /// `lower_templates`.
    pub(crate) fn lower_templates(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Lint missing template arguments in instantiation and specialization.
        // This is required by the BSL spec in order to simplify implementation.
        for (pattern, symbol_name) in [("t<>AA", 4), ("t<>A<..>A", 8), ("tAA", 2), ("tA<..>A", 6)] {
            parser.global_scope().foreach_match(pattern, |toks| {
                if toks[symbol_name].next().scope().type_() != ScopeType::Template {
                    self.report_error(
                        toks[symbol_name],
                        "Template instantiation and specialization require explicit template arguments",
                    );
                }
            });
        }

        // Delete templated struct and function definitions (not methods! see later).
        // They were already parsed by `SourceProcessor::parse_namespace_symbols`.
        parser.global_scope().foreach_match("t<..>", |toks| {
            // Only process global templates, not methods.
            if toks[0].scope() != parser.global_scope() {
                return;
            }
            // Default arguments are not supported.
            toks[1].scope().foreach_token(TokenType::Assign, |tok| {
                self.report_error(tok, "Default arguments are not supported inside template declaration");
            });

            let mut end = toks[0].find_next(TokenType::BracketOpen).scope().back();
            if toks[4].next() == TokenType::Struct {
                // Capture end semicolon.
                end = end.next();
            }
            // This can fail as it might try to erase templated method inside templated struct.
            parser.erase_try((toks[0], end));
        });
        parser.apply_mutations()?;

        // Deduplicate symbols (can happen because the main file is parsed twice).
        let unique_symbols = self.unique_template_definitions();

        // Process struct first, so methods can instantiate inside them.
        for template_def in unique_symbols.iter().filter(|template_def| template_def.is_struct) {
            self.process_template(template_def, parser, Token::invalid(parser))?;
        }
        parser.apply_mutations()?;

        // Then process methods. We can only process methods if their struct exists in the same file.
        // This holds true for instantiated struct templates.
        let mut result = Ok(());
        parser.global_scope().foreach_struct(|_, _, _, body| {
            body.foreach_match("t<..>", |toks| {
                if result.is_err() {
                    return;
                }
                // Since this can be an instantiated struct, we need to make sure to instantiate its own
                // methods. Hence the need to parse the definition.
                let template_def =
                    Self::parse_template_definition(parser, toks[0], true, toks[0].scope(), self.filepath());
                // Insertion point of the instantiation.
                let method_end = toks[0].find_next(TokenType::BracketOpen).scope().back();

                result = self.process_template(&template_def, parser, method_end);
                // Delete definitions.
                parser.erase((toks[0], method_end));
            });
        });
        result?;

        // For each template definition, process all instantiation.
        for template_def in
            unique_symbols.iter().filter(|template_def| !template_def.is_struct && !template_def.is_method)
        {
            self.process_template(template_def, parser, Token::invalid(parser))?;
        }
        parser.apply_mutations()?;

        // Remove template instantiation afterward.
        parser.global_scope().foreach_token(TokenType::Template, |tok| {
            if tok.next() == '<' {
                self.report_error(tok, "Invalid template definition");
            } else {
                parser.erase((tok, tok.find_next(TokenType::SemiColon)));
            }
        });
        parser.apply_mutations()?;

        // Process calls to templated types or functions.
        parser.global_scope().foreach_match("A<..>", |tokens| Self::mangle_in_place(parser, tokens[1].scope()));
        parser.apply_mutations()?;
        Ok(())
    }

    /// The first definition under each name, in the order of the original's `std::unordered_map`.
    fn unique_template_definitions(&self) -> Vec<TemplateDefinition> {
        let metadata_ = self.metadata_.borrow();
        let mut names: Vec<String> = Vec::new();
        let mut definitions: Vec<&TemplateDefinition> = Vec::new();
        for symbol in &metadata_.template_definitions {
            let name = format!("{}{}", symbol.name_space, symbol.identifier);
            if !names.contains(&name) {
                names.push(name);
                definitions.push(symbol);
            }
        }
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        msvc_hash_order(&names).into_iter().filter_map(|i| definitions.get(i)).map(|def| (*def).clone()).collect()
    }
}
