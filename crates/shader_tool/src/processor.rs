// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/processor.hh and processor.cc (v5.3.1).

//! The shader source processor: it turns a source file into text every GPU backend can read, by a chain of steps
//! chosen by the file's language. Steps queue text mutations on the intermediate form and fill the metadata.
//!
//! PORTED SO FAR: the steps of `convert_bsl_legacy` up to its early exit for `#pragma no_processing` files, and
//! the include scan. Everything after answers "not ported: <name>" as an error, never a guessed text.
//!
//! The metadata sits in a `RefCell`: the original's steps fill it from inside the walkers' callbacks while the
//! intermediate form holds the error handler, so the steps take `&self`.

use std::cell::RefCell;

use crate::enums::{Language, ScopeType};
use crate::intermediate::{IntermediateForm, ParserException};
use crate::lexit::TokenType;
use crate::metadata::{self, hash};
use crate::token::Token;
use crate::token_stream::{LexerFn, ParserFn};
use crate::utils::{self, Error, ErrorHandler};

/// `language_from_filename`.
pub fn language_from_filename(filename: &str) -> Language {
    if filename.ends_with(".msl") {
        return Language::MSL;
    }
    if filename.ends_with(".glsl") {
        return Language::GLSL;
    }
    if filename.ends_with(".bsl.hh") {
        return Language::BSL;
    }
    if filename.ends_with("_infos.hh") {
        return Language::INFO;
    }
    if filename.ends_with(".hh") {
        return Language::CPP;
    }
    Language::UNKNOWN
}

/// `SourceProcessor::Parser`: the intermediate form with the full lexer and the full parser.
pub type Parser<'e> = IntermediateForm<'e>;

/// `SourceProcessor::Result`: the lowered source, the metadata and the first error.
pub type ConvertResult = (String, metadata::Source, Option<Error>);

/// `std::string::find(needle, from)`.
fn find_from(s: &str, needle: &str, from: usize) -> Option<usize> {
    s.get(from..).and_then(|tail| tail.find(needle)).map(|i| i + from)
}

/// `str_view_exclusive`: a token's text without its first and last character.
fn str_view_exclusive<'a>(tok: Token<'a>) -> &'a str {
    let str_ = tok.str();
    if str_.len() < 2 {
        return "";
    }
    str_.get(1..str_.len() - 1).unwrap_or("")
}

/// Shader source preprocessor that allow to mutate shader sources into cross API source that can be interpreted
/// by the different GPU backends. Some syntax are mutated or reported as incompatible.
#[derive(Debug)]
pub struct SourceProcessor {
    source_: String,
    filepath_: String,
    filename: String,
    metadata_: RefCell<metadata::Source>,
    file_list_: Vec<String>,
    language_: Language,
    error_handler: ErrorHandler,
}

impl SourceProcessor {
    pub const NAMESPACE_SEPARATOR: &'static str = "_";
    pub const METHOD_CALL_PREFIX: &'static str = "_";
    pub const LINTED_STRUCT_SUFFIX: &'static str = "_host_shared_";
    pub const UNIFORM_STRUCT_SUFFIX: &'static str = "uniform_";

    pub fn new(source: &str, filepath: &str, language: Language, file_list: &[String]) -> Self {
        let filename = filepath.rfind('/').and_then(|slash| filepath.get(slash + 1..)).unwrap_or(filepath).to_owned();
        SourceProcessor {
            source_: source.to_owned(),
            filepath_: filepath.to_owned(),
            error_handler: ErrorHandler::new(&filename),
            filename,
            metadata_: RefCell::new(metadata::Source::default()),
            file_list_: file_list.to_vec(),
            language_: language,
        }
    }

    /// The path the source was read from.
    pub fn filepath(&self) -> &str {
        &self.filepath_
    }

    /// The files an include may name.
    pub fn file_list(&self) -> &[String] {
        &self.file_list_
    }

    fn report_error(&self, tok: Token<'_>, message: &str) {
        self.error_handler.report(tok, message);
    }

    fn report_error_at(&self, row: usize, column: usize, line: &str, message: &str) {
        self.error_handler.report_at(row as i32, column as i32, line, message);
    }

    /// `Parser parser(error_handler)`.
    fn new_parser(&self) -> Result<Parser<'_>, ParserException> {
        IntermediateForm::new_empty(LexerFn::FullLexer, ParserFn::FullParser, &self.error_handler)
    }

    fn result(&self, source: String) -> ConvertResult {
        (source, self.metadata_.borrow().clone(), self.error_handler.error())
    }

    /// What stands for a part of the original that isn't ported: an error that names it.
    fn not_ported(&self, name: &str) -> ParserException {
        self.report_error_at(0, 0, "", &format!("not ported: {name}"));
        ParserException
    }

    /// `convert`.
    pub fn convert(&self, external_sources_symbols: metadata::Source) -> ConvertResult {
        match self.language_ {
            Language::INFO => self.convert_not_ported("convert_info"),
            // Should become BSL, but until the new compiler is fully working, fallback to the legacy path.
            Language::CPP => {
                if self.filename.starts_with("eevee_") || self.filename.starts_with("draw_") {
                    self.convert_not_ported("convert_bsl")
                } else {
                    self.convert_bsl_legacy(external_sources_symbols)
                }
            }
            Language::BSL => self.convert_not_ported("convert_bsl"),
            Language::BLENDER_GLSL => self.convert_bsl_legacy(external_sources_symbols),
            Language::MSL => self.convert_not_ported("convert_msl"),
            Language::GLSL => self.convert_not_ported("convert_glsl"),
            _ => {
                *self.metadata_.borrow_mut() = metadata::Source::default();
                self.report_error_at(0, 0, "", "Unknown file type");
                self.result(String::new())
            }
        }
    }

    // NOT PORTED: convert_glsl, convert_msl, convert_bsl (the newer compiler's chain), convert_info.
    fn convert_not_ported(&self, name: &str) -> ConvertResult {
        *self.metadata_.borrow_mut() = metadata::Source::default();
        let _ = self.not_ported(name);
        self.result(String::new())
    }

    /// `convert_bsl_legacy`.
    fn convert_bsl_legacy(&self, external_sources_symbols: metadata::Source) -> ConvertResult {
        {
            let mut metadata_ = self.metadata_.borrow_mut();
            *metadata_ = metadata::Source::default();
            // Only use symbols and templates from external sources.
            metadata_.symbol_table.extend(external_sources_symbols.symbol_table);
            metadata_.template_definitions.extend(external_sources_symbols.template_definitions);
            // Set line number for each symbol to 0 as they are defined outside of the target file.
            for symbol in &mut metadata_.symbol_table {
                symbol.definition_line = 0;
            }
        }

        let str_ = self.remove_comments(&self.source_);

        let Ok(mut parser) = self.new_parser() else { return self.result(String::new()) };
        match self.convert_bsl_legacy_steps(&mut parser, &str_) {
            Ok(str_) => self.result(str_),
            // Output the current source state for inspection.
            Err(ParserException) => {
                let state = parser.result_get().to_owned();
                self.result(state)
            }
        }
    }

    /// The `try` block of `convert_bsl_legacy`.
    fn convert_bsl_legacy_steps(&self, parser: &mut Parser<'_>, str_: &str) -> Result<String, ParserException> {
        parser.set_str(str_)?;

        self.disabled_code_mutation(parser, false)?;
        // Legacy GLSL compat.
        self.threadgroup_variables_parse_and_remove(parser)?;
        self.parse_builtins_parser(parser, &self.filename)?;
        // Preprocessor directive parsing & linting.
        self.lint_pragma_once(parser, &self.filename);
        self.parse_pragma_runtime_generated(parser);
        self.parse_includes(parser)?;
        self.parse_defines(parser);
        self.parse_library_functions(parser)?;
        self.lower_preprocessor(parser)?;

        parser.apply_mutations()?;

        // Early out for certain files.
        if parser.str().contains("\n#pragma no_processing") {
            self.cleanup_whitespace(parser, false)?;
            return Ok(Self::line_directive_prefix(&self.filename) + parser.result_get());
        }

        // NOT PORTED: the lowering steps of the legacy compiler, from lower_namesless_parameters to
        // cleanup_line_directives.
        Err(self.not_ported("the lowering steps of convert_bsl_legacy"))
    }

    /// `parse_include_and_symbols`: what a file includes, and the symbols it defines for the files that include it.
    pub fn parse_include_and_symbols(&self) -> metadata::Source {
        *self.metadata_.borrow_mut() = metadata::Source::default();

        let str_ = self.remove_comments(&self.source_);

        let Ok(mut parser) = self.new_parser() else { return metadata::Source::default() };
        let steps = |parser: &mut Parser<'_>| -> Result<(), ParserException> {
            parser.set_str(&str_)?;
            self.disabled_code_mutation(parser, false)?;
            self.parse_pragma_runtime_generated(parser);
            self.parse_includes(parser)?;
            parser.apply_mutations()?;
            self.lower_preprocessor(parser)?;
            parser.apply_mutations()?;
            // NOT PORTED: lower_namesless_parameters, lower_attribute_sequences, lower_strings_sequences,
            // lower_swizzle_methods, lower_classes, lower_noop_keywords, lower_trailing_comma_in_list,
            // lower_comma_separated_declarations, lower_assert, lower_implicit_member and parse_local_symbols.
            // Until they are, the result carries the includes but no symbols and no templates; the legacy chain,
            // their one reader, stops before it would read them.
            Ok(())
        };
        match steps(&mut parser) {
            Ok(()) => self.metadata_.borrow().clone(),
            // Expect that the parsing will generate error when the file itself is compiled.
            Err(ParserException) => metadata::Source::default(),
        }
    }

    /// `remove_comments(const string &)`: both comment styles blanked in a single left-to-right pass, so that a
    /// comment opener found inside another comment is ignored.
    pub fn remove_comments(&self, str_: &str) -> String {
        let mut out_str = str_.as_bytes().to_vec();
        let size = out_str.len();
        let find_byte = |out_str: &[u8], byte: u8, from: usize| {
            out_str.iter().skip(from).position(|b| *b == byte).map(|i| i + from)
        };

        let mut cursor = 0;
        while let Some(found) = find_byte(&out_str, b'/', cursor) {
            cursor = found;
            if cursor + 1 >= size {
                break;
            }
            let next = out_str.get(cursor + 1).copied().unwrap_or(0);
            if next == b'/' {
                // Single-line comment.
                let end = find_byte(&out_str, b'\n', cursor + 2).unwrap_or(size);
                for byte in out_str.iter_mut().take(end).skip(cursor) {
                    *byte = b' ';
                }
                cursor = end;
            } else if next == b'*' {
                // Multi-line comment. Keep the newlines to preserve line numbers.
                let end = out_str.windows(2).skip(cursor + 2).position(|pair| pair == b"*/").map(|i| i + cursor + 2);
                let Some(end) = end else {
                    let text = String::from_utf8_lossy(&out_str);
                    self.report_error_at(
                        utils::line_number(&text, cursor),
                        utils::char_number(&text, cursor),
                        &utils::line_str(&text, cursor),
                        "Malformed multi-line comment.",
                    );
                    break;
                };
                for byte in out_str.iter_mut().take(end + 2).skip(cursor) {
                    if *byte != b'\n' {
                        *byte = b' ';
                    }
                }
                cursor = end + 2;
            } else {
                cursor += 1;
            }
        }
        // Only whole comments were blanked, so the text is still what it was outside of them.
        String::from_utf8(out_str).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
    }

    /// `cleanup_whitespace`: remove trailing white spaces.
    fn cleanup_whitespace(&self, parser: &mut Parser<'_>, do_leading: bool) -> Result<(), ParserException> {
        {
            let str_ = parser.str();
            let bytes = str_.as_bytes();
            if do_leading {
                // Cleanup leading white-spaces at the start of the file.
                // Only to be done if there is a line directive at the top of the file.
                let first_char = bytes.iter().position(|b| !matches!(b, b' ' | b'\n'));
                if let Some(first_char) = first_char
                    && first_char != 0
                {
                    parser.replace((0usize, first_char - 1), "");
                }
            }
            let mut from = 0;
            while let Some(last_whitespace) = find_from(str_, " \n", from) {
                // `find_last_not_of(" ", last_whitespace)`, and the start of the text when there is none.
                let first_not_whitespace =
                    bytes.iter().take(last_whitespace + 1).rposition(|b| *b != b' ').unwrap_or(0);
                parser.replace((first_not_whitespace + 1, last_whitespace), "");
                from = last_whitespace + 1;
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `parse_defines`: parse defines in order to output them with the create infos.
    /// This allow the create infos to use shared defines values.
    fn parse_defines(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_match_with_preprocessor("#A", |tokens| {
            if tokens[1].str() == "define" {
                if tokens[1].next().str().starts_with("gather_") {
                    // WORKAROUND: Avoid warning caused by EEVEE macro setup.
                    return;
                }
                let define = tokens[1].next().scope().str_with_whitespace().to_owned();
                self.metadata_.borrow_mut().create_infos_defines.push(define);
            }
            if tokens[1].str() == "undef" {
                let define = tokens[1].next().scope().str_with_whitespace().to_owned();
                self.metadata_.borrow_mut().create_infos_defines.push(define);
            }
        });
    }

    /// `parse_includes`.
    fn parse_includes(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        let filename = self.filename.as_str();
        parser.global_scope().foreach_match_with_preprocessor("#A\"", |tokens| {
            if tokens[1].str() != "include" {
                return;
            }
            let mut dependency_name = str_view_exclusive(tokens[2]);

            if dependency_name.contains("defines.hh")
                /* WORKAROUND(fclem): Only needed in EEVEE and overlays for now.
                 * Needs the file to be in the same folder. */
                || (dependency_name.ends_with(".bsl.hh")
                    && filename.ends_with(".bsl.hh")
                    && ((dependency_name.starts_with("eevee_") && filename.starts_with("eevee_"))
                        || (dependency_name.starts_with("overlay_") && filename.starts_with("overlay_"))))
            {
                // Dependencies between create infos are not needed for reflections.
                // Only the dependencies on the defines are needed.
                let dependency = if dependency_name.ends_with(".bsl.hh") {
                    format!("{dependency_name}.info")
                } else {
                    dependency_name.to_owned()
                };
                self.metadata_.borrow_mut().create_infos_dependencies.push(dependency);
            }

            if dependency_name == "BLI_utildefines_variadic.hh" {
                // Skip GLSL-C++ stubs. They are only for IDE linting.
                parser.erase((tokens.front(), tokens.back()));
                return;
            }
            if dependency_name == "gpu_shader_compat.hh" {
                // Skip GLSL-C++ stubs. They are only for IDE linting.
                parser.erase((tokens.front(), tokens.back()));
                return;
            }
            if dependency_name.contains("gpu_shader_create_info.hh") {
                // Skip info files. They are only for IDE linting.
                parser.erase((tokens.front(), tokens.back()));
                return;
            }

            if dependency_name.contains("infos/") {
                dependency_name = dependency_name.get(6..).unwrap_or("");
            }

            if dependency_name == filename {
                self.report_error(tokens[2], "Recursive include");
            }

            self.metadata_.borrow_mut().dependencies.push(dependency_name.to_owned());
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `has_pragma`: check for existence of preprocessor pragma in file.
    pub fn has_pragma(parser: &Parser<'_>, pragma_str: &str) -> bool {
        let mut has_pragma = false;
        // Can't use foreach_match because it skips preprocessor scopes.
        parser.global_scope().foreach_token(TokenType::Hash, |tok| {
            if tok.scope().type_() == ScopeType::Preprocessor
                && tok.next_n(1).str() == "pragma"
                && tok.next_n(2).str() == pragma_str
            {
                has_pragma = true;
            }
        });
        has_pragma
    }

    /// `parse_pragma_runtime_generated`.
    fn parse_pragma_runtime_generated(&self, parser: &Parser<'_>) {
        if Self::has_pragma(parser, "runtime_generated") {
            self.metadata_.borrow_mut().builtins.push(metadata::Builtin::runtime_generated);
        }
    }

    /// `lint_pragma_once`.
    fn lint_pragma_once(&self, parser: &Parser<'_>, filename: &str) {
        if !filename.contains("_lib.") && !filename.contains(".hh") {
            return;
        }
        if !Self::has_pragma(parser, "once") {
            self.report_error(parser.get(0), "Header files must contain #pragma once directive.");
        }
    }

    /// The first closure of `disabled_code_mutation`.
    fn process_disabled_scope(&self, parser: &Parser<'_>, start_tok: Token<'_>) {
        // Search for endif with the same indentation. Assume formatted input.
        let end_str = format!("{}endif", start_tok.str_with_whitespace());
        let Some(scope_end) = find_from(parser.str(), &end_str, start_tok.str_index_start()) else {
            self.report_error(start_tok, "Couldn't find end of disabled scope.");
            return;
        };
        // Search for else/elif with the same indentation. Assume formatted input.
        let else_str = format!("{}el", start_tok.str_with_whitespace());
        let scope_else = find_from(parser.str(), &else_str, start_tok.str_index_start());
        match scope_else {
            // Only erase the content and keep the preprocessor directives.
            Some(scope_else) if scope_else < scope_end => {
                parser.erase((start_tok.line_end() + 1, scope_else.wrapping_sub(1)));
            }
            // Erase the content and the preprocessor directives.
            _ => parser.erase((start_tok.str_index_start(), scope_end + end_str.len())),
        }
    }

    /// The second closure of `disabled_code_mutation`.
    fn process_enabled_scope(&self, parser: &Parser<'_>, start_tok: Token<'_>) {
        // Search for endif with the same indentation. Assume formatted input.
        let end_str = format!("{}endif", start_tok.str_with_whitespace());
        let Some(scope_end) = find_from(parser.str(), &end_str, start_tok.str_index_start()) else {
            self.report_error(start_tok, "Couldn't find end of enabled scope.");
            return;
        };
        // Find where the #if 1 line ends to start keeping content
        let code_start = start_tok.line_end() + 1;
        // Search for else/elif with the same indentation.
        let else_str = format!("{}el", start_tok.str_with_whitespace());
        let scope_else = find_from(parser.str(), &else_str, start_tok.str_index_start());
        // Erase the initial #if 1 directive line
        parser.erase((start_tok.str_index_start(), code_start.wrapping_sub(1)));
        match scope_else {
            // Erase the disabled #else/#elif block up to the end of #endif
            Some(scope_else) if scope_else < scope_end => parser.erase((scope_else, scope_end + end_str.len())),
            // If there's no #else branch, erase just the #endif directive line
            _ => parser.erase((scope_end, scope_end + end_str.len())),
        }
    }

    /// `disabled_code_mutation(Parser &, bool)`.
    fn disabled_code_mutation(&self, parser: &mut Parser<'_>, new_bsl_compiler: bool) -> Result<(), ParserException> {
        {
            let parser = &*parser;
            let disabled = |name: &str| name == "GPU_SHADER" || (new_bsl_compiler && name == "BSL_530");

            parser.global_scope().foreach_match_with_preprocessor("#AA", |tokens| {
                if tokens[1].str() != "ifndef" {
                    return;
                }
                if disabled(tokens[2].str()) {
                    self.process_disabled_scope(parser, tokens[0]);
                }
            });

            parser.global_scope().foreach_match_with_preprocessor("#i!A(A)", |tokens| {
                if tokens[1].str() != "if" || tokens[3].str() != "defined" {
                    return;
                }
                if disabled(tokens[5].str()) {
                    self.process_disabled_scope(parser, tokens[0]);
                }
            });

            parser.global_scope().foreach_match_with_preprocessor("#i1", |tokens| {
                if tokens[1].str() == "if" {
                    if tokens[2].str() == "0" {
                        self.process_disabled_scope(parser, tokens[0]);
                    } else if tokens[2].str() == "1" {
                        self.process_enabled_scope(parser, tokens[0]);
                    }
                }
            });
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_preprocessor`.
    fn lower_preprocessor(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Remove unsupported directives.
        parser.global_scope().foreach_match_with_preprocessor("#A", |tokens| {
            if tokens[1].str() == "pragma" {
                let next = tokens[1].next();
                if next.str() == "once" || next.str() == "runtime_generated" {
                    parser.erase((tokens.front(), next));
                }
            } else if tokens[1].str() == "include" && tokens[1].next() == TokenType::String {
                parser.erase((tokens.front(), tokens[1].next()));
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `threadgroup_variables_parse_and_remove(Parser &)`.
    fn threadgroup_variables_parse_and_remove(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_match("AAA", |tokens| {
            let (shared_tok, type_, name) = (tokens[0], tokens[1], tokens[2]);
            let decl_end = name.find_next(TokenType::SemiColon);
            if shared_tok.str() == "shared" {
                self.metadata_.borrow_mut().shared_variables.push(metadata::SharedVariable {
                    type_: type_.str().to_owned(),
                    name: parser.substr_range_inclusive(name, decl_end.prev()),
                });
                parser.erase((shared_tok, decl_end));
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `parse_library_functions`: the `[[node]]` functions, which the material code writer calls by name.
    fn parse_library_functions(&self, parser: &Parser<'_>) -> Result<(), ParserException> {
        use metadata::{ArgumentFormat, FunctionFormat, Qualifier, Type};

        parser.global_scope().foreach_function(|is_static, fn_type, fn_name, fn_args, _is_const, _body| {
            let first_tok = if is_static { fn_type.prev() } else { fn_type };
            let attributes = first_tok.attribute_before();
            if !attributes.contains_str("node") {
                return;
            }
            if fn_type.str() != "void" {
                self.report_error(fn_type, "Expected void return type for node function");
                return;
            }
            if fn_args.token_count() <= 3 {
                self.report_error(fn_type, "Expected at least one argument for node function");
                return;
            }

            let mut fn_ = FunctionFormat { name: fn_name.str().to_owned(), arguments: Vec::new() };

            fn_args.foreach_scope(ScopeType::FunctionArg, |arg| {
                // Note: There is no array support.
                let mut curr = arg.front();
                // Skip attribute.
                if curr == '[' {
                    curr = curr.scope().back().next();
                }
                // Skip const.
                if curr.str() == "const" {
                    curr = curr.next();
                }
                // Parse qualifier.
                let mut qualifier = "in";
                if curr.str() == "in" {
                    qualifier = "in";
                    curr = curr.next();
                } else if curr.str() == "out" {
                    qualifier = "out";
                    curr = curr.next();
                }
                // Parse the type.
                let type_tok = curr;
                let type_ = curr.str();
                curr = curr.next();
                // Skip optional parenthesis.
                if curr == '(' {
                    curr = curr.next();
                }
                // Reference.
                if curr == '&' {
                    qualifier = "out";
                }
                if type_ == "ShadingData" || type_ == "KernelGlobals" {
                    // They are technically inout, but we declare them at the end of the input list.
                    qualifier = "in";
                }

                let qualifier_enum = Qualifier(hash(qualifier));
                let type_enum = Type(hash(type_));

                if !matches!(qualifier_enum, Qualifier::in_ | Qualifier::out | Qualifier::inout) {
                    self.report_error(arg.front(), &format!("Unknown qualifier '{qualifier}'"));
                }
                let known_type = matches!(
                    type_enum,
                    Type::float1
                        | Type::float2
                        | Type::float3
                        | Type::float4
                        | Type::float3x3
                        | Type::float4x4
                        | Type::int1
                        | Type::int2
                        | Type::int3
                        | Type::int4
                        | Type::bool1
                        | Type::sampler1DArray
                        | Type::sampler2DArray
                        | Type::sampler2D
                        | Type::sampler3D
                        | Type::Closure
                        | Type::KernelGlobals
                        | Type::ShadingData
                );
                if !known_type {
                    self.report_error(type_tok, &format!("Invalid type for node function '{type_}'"));
                }
                fn_.arguments.push(ArgumentFormat { qualifier: qualifier_enum, type_: type_enum });
            });

            self.metadata_.borrow_mut().functions.push(fn_);
        });

        if self.error_handler.has_error() {
            return Err(ParserException);
        }
        Ok(())
    }

    /// `parse_builtins(const string &, const string &, bool)`.
    ///
    /// The original also looks for `assert` when built with `WITH_GPU_SHADER_ASSERT`, which release builds are not.
    pub fn parse_builtins(&self, str_: &str, filename: &str, pure_glsl: bool) {
        let skip_drw_debug = filename == "draw_debug_draw.bsl.hh"
            || filename == "draw_debug_infos.hh"
            || filename == "draw_debug_draw_display.bsl.hh"
            || filename == "draw_shader_shared.hh";
        // TODO: This can trigger false positive caused by disabled #if blocks.
        let mut tokens = vec![
            "gl_FragCoord",
            "gl_FragStencilRefARB",
            "gl_FrontFacing",
            "gl_GlobalInvocationID",
            "gpu_InstanceIndex",
            "gpu_BaseInstance",
            "gl_InstanceID",
            "gl_LocalInvocationID",
            "gl_LocalInvocationIndex",
            "gl_NumWorkGroup",
            "gl_PointCoord",
            "gl_PointSize",
            "gl_PrimitiveID",
            "gl_VertexID",
            "gl_WorkGroupID",
            "gl_WorkGroupSize",
        ];
        if pure_glsl {
            // Only parsed for Python GLSL sources as false positive of this are costly.
            tokens.push("gl_ClipDistance");
        } else {
            // Assume blender GLSL or BSL.
            tokens.push("drw_debug_");
        }
        for token in tokens {
            if skip_drw_debug && token == "drw_debug_" {
                continue;
            }
            if str_.contains(token) {
                self.metadata_.borrow_mut().builtins.push(metadata::Builtin(hash(token)));
            }
        }
    }

    /// `parse_builtins(Parser &, const std::string &)`.
    fn parse_builtins_parser(&self, parser: &mut Parser<'_>, filename: &str) -> Result<(), ParserException> {
        parser.apply_mutations()?;
        self.parse_builtins(parser.str(), filename, false);
        Ok(())
    }

    /// `line_directive_prefix`: return `#line 1 filename\n`.
    ///
    /// NOTE: This is not supported by GLSL. All line directives are muted at runtime and the sources are scanned
    /// after error reporting for the locating the muted line.
    pub fn line_directive_prefix(filename: &str) -> String {
        format!("#line 1 \"{filename}\"\n")
    }
}
