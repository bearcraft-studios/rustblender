// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/processor.hh and processor.cc (v5.3.1).

//! The shader source processor: it turns a source file into text every GPU backend can read, by a chain of steps
//! chosen by the file's language. Steps queue text mutations on the intermediate form and fill the metadata.
//!
//! The steps only the legacy compiler takes are in processor_legacy.rs.
//!
//! The metadata sits in a `RefCell`: the original's steps fill it from inside the walkers' callbacks while the
//! intermediate form holds the error handler, so the steps take `&self`.

use std::cell::{Cell, OnceCell, RefCell};
use std::sync::Arc;

use crate::ast::{
    AccessSpecifier, FuncArg, FuncCall, FuncDecl, IdType, InitializerList, Preprocessor, TemplateExplicit,
};
use crate::bsl::symbol_table::SymbolTable;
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

/// Values that stay where they are while more are added, so that references to them last as long as the arena: the
/// original's `vector<unique_ptr<Parser>>`.
#[derive(Debug)]
struct Arena<T> {
    item: OnceCell<T>,
    next: OnceCell<Box<Arena<T>>>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Arena { item: OnceCell::new(), next: OnceCell::new() }
    }
}

impl<T> Arena<T> {
    fn alloc(&self, value: T) -> &T {
        let mut slot = self;
        while slot.item.get().is_some() {
            slot = slot.next.get_or_init(Box::default);
        }
        slot.item.get_or_init(|| value)
    }
}

/// `SourceProcessor::SourceManager`: the included files' processors (their parsers report to them) and parsers. The
/// symbol table points into the parsers' trees.
struct SourceManager<'a, 'e> {
    processors: &'e Arena<SourceProcessor>,
    parsers: &'a Arena<Parser<'e>>,
    include_id: Cell<i32>,
}

impl SourceManager<'_, '_> {
    /// To be called after all own include of a file have been processed.
    fn include_id_get(&self) -> i32 {
        let id = self.include_id.get();
        self.include_id.set(id + 1);
        id
    }
}

/// The types a `[[node]]` function may take.
fn is_node_function_type(type_: metadata::Type) -> bool {
    use metadata::Type;
    matches!(
        type_,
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
    )
}

/// `std::stol`: the digits a text begins with.
pub(crate) fn leading_number(str_: &str) -> i64 {
    let end = str_.find(|c: char| !c.is_ascii_digit()).unwrap_or(str_.len());
    str_.get(..end).and_then(|digits| digits.parse().ok()).unwrap_or(0)
}

/// Shader source preprocessor that allow to mutate shader sources into cross API source that can be interpreted
/// by the different GPU backends. Some syntax are mutated or reported as incompatible.
#[derive(Debug)]
pub struct SourceProcessor {
    source_: String,
    filepath_: String,
    pub(crate) filename: String,
    pub(crate) metadata_: RefCell<metadata::Source>,
    file_list_: Arc<[String]>,
    language_: Language,
    pub(crate) error_handler: ErrorHandler,
}

impl SourceProcessor {
    pub const NAMESPACE_SEPARATOR: &'static str = "_";
    pub const METHOD_CALL_PREFIX: &'static str = "_";
    pub const LINTED_STRUCT_SUFFIX: &'static str = "_host_shared_";
    pub const UNIFORM_STRUCT_SUFFIX: &'static str = "uniform_";

    pub fn new(source: &str, filepath: &str, language: Language, file_list: &[String]) -> Self {
        Self::with_files(source, filepath, language, file_list.into())
    }

    /// `new` with a list of files that is shared rather than copied.
    pub fn with_files(source: &str, filepath: &str, language: Language, file_list: Arc<[String]>) -> Self {
        let filename = filepath.rfind('/').and_then(|slash| filepath.get(slash + 1..)).unwrap_or(filepath).to_owned();
        SourceProcessor {
            source_: source.to_owned(),
            filepath_: filepath.to_owned(),
            error_handler: ErrorHandler::new(&filename),
            filename,
            metadata_: RefCell::new(metadata::Source::default()),
            file_list_: file_list,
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

    pub(crate) fn report_error(&self, tok: Token<'_>, message: &str) {
        self.error_handler.report(tok, message);
    }

    pub(crate) fn report_error_at(&self, row: usize, column: usize, line: &str, message: &str) {
        self.error_handler.report_at(row as i32, column as i32, line, message);
    }

    /// `Parser parser(error_handler)`.
    pub(crate) fn new_parser(&self) -> Result<Parser<'_>, ParserException> {
        IntermediateForm::new_empty(LexerFn::FullLexer, ParserFn::FullParser, &self.error_handler)
    }

    fn result(&self, source: String) -> ConvertResult {
        (source, self.metadata_.borrow().clone(), self.error_handler.error())
    }

    /// `convert`.
    pub fn convert(&self, external_sources_symbols: metadata::Source) -> ConvertResult {
        match self.language_ {
            Language::INFO => self.convert_info(),
            // Should become BSL, but until the new compiler is fully working, fallback to the legacy path.
            Language::CPP => {
                if self.filename.starts_with("eevee_") || self.filename.starts_with("draw_") {
                    self.convert_bsl()
                } else {
                    self.convert_bsl_legacy(external_sources_symbols)
                }
            }
            Language::BSL => self.convert_bsl(),
            Language::BLENDER_GLSL => self.convert_bsl_legacy(external_sources_symbols),
            Language::MSL => self.convert_msl(),
            Language::GLSL => self.convert_glsl(),
            _ => {
                *self.metadata_.borrow_mut() = metadata::Source::default();
                self.report_error_at(0, 0, "", "Unknown file type");
                self.result(String::new())
            }
        }
    }

    /// `convert_msl`: Metal's own sources.
    fn convert_msl(&self) -> ConvertResult {
        *self.metadata_.borrow_mut() = metadata::Source::default();
        let str_ = self.remove_comments(&self.source_);
        let cleaned = self.run_steps(LexerFn::SimpleLexer, ParserFn::DummyParser, |parser| {
            parser.set_str(&str_)?;
            // Remove trailing white space as they make the subsequent regex much slower.
            self.cleanup_whitespace(parser, false)
        });
        let Ok(str_) = self.dummy_parsed(&cleaned.0, |parser| self.threadgroup_variables_parse_and_remove(parser))
        else {
            return self.result(cleaned.0);
        };
        let Ok(mut parser) = self.new_parser() else { return self.result(String::new()) };
        parser.language = Language::MSL;
        let steps = |parser: &mut Parser<'_>| -> Result<(), ParserException> {
            parser.set_str(&str_)?;
            self.parse_pragma_runtime_generated(parser);
            self.parse_includes(parser)?;
            self.lower_preprocessor(parser)
        };
        let has_stopped = steps(&mut parser).is_err();
        let str_ = parser.result_get().to_owned();
        if has_stopped {
            // Output the current source state for inspection.
            return self.result(str_);
        }
        match self.inject_glsl_macros(&str_) {
            Ok(text) => self.result(text),
            Err(ParserException) => self.result(str_),
        }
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

        // Lower high level parsing complexity.
        // Merge tokens that can be combined together,
        // remove the token that are unsupported or that are noop.
        // All these steps should be independent.
        self.lower_namesless_parameters(parser);
        self.lower_attribute_sequences(parser)?;
        self.lower_strings_sequences(parser)?;
        self.lower_swizzle_methods(parser);
        self.lower_binary_literals(parser);
        self.lower_classes(parser);
        self.lower_noop_keywords(parser);
        self.lower_trailing_comma_in_list(parser);
        self.lower_comma_separated_declarations(parser);
        self.lower_assert(parser, &self.filename)?;
        // Lower implicit members before we remove SRT member from their struct.
        self.lower_implicit_member(parser)?;
        parser.apply_mutations()?;

        self.parse_local_symbols(parser);

        // Linting phase. Detect valid syntax with invalid usage.
        self.lint_unbraced_statements(parser);
        self.lint_reserved_tokens(parser);
        self.lint_attributes(parser)?;
        self.lint_global_scope_constants(parser);
        self.lint_constructors(parser);
        self.lint_forward_declared_structs(parser);

        // All mutations that needs to also be applied on template definitions.
        self.lower_pre_template(parser)?;
        // Lower templates.
        self.lower_templates(parser)?;
        // Lower unions and then lint shared structures.
        self.lower_unions(parser)?;
        self.lower_host_shared_structures(parser)?;
        // Lower enums.
        self.lower_enums(parser)?;
        // Lower SRT and Interfaces.
        self.lower_entry_points(parser)?;
        self.lower_pipeline_definition(parser, &self.filename);
        self.lower_resource_table(parser)?;
        self.lower_resource_access_functions(parser)?;
        // Lower class methods.
        self.lower_default_constructors(parser);
        self.lower_function_default_arguments(parser)?;
        self.lower_method_definitions(parser)?;
        self.lower_method_calls(parser, true)?;
        self.lower_empty_struct(parser)?;
        // Lower SRT accesses.
        self.lower_srt_member_access(parser)?;
        self.lower_srt_arguments(parser)?;
        self.lower_entry_points_signature(parser)?;
        self.lower_stage_function(parser)?;
        // Lower string, assert, printf.
        self.lower_strings(parser)?;
        self.lower_printf(parser)?;
        // Lower other C++ constructs.
        self.lower_implicit_return_types(parser);
        self.lower_initializer_implicit_types(parser)?;
        self.lower_designated_initializers(parser)?;
        self.lower_aggregate_initializers(parser)?;
        self.lower_array_initializations(parser)?;
        self.lower_scope_resolution_operators(parser)?;
        self.lower_structured_bindings(parser)?;
        self.lower_tests(parser, "")?;
        // Lower references.
        self.lower_reference_arguments(parser)?;
        self.lower_reference_variables(parser)?;
        // Lower control flow.
        self.lower_static_branch(parser)?;
        // Unroll last to avoid processing more tokens in other phases.
        self.lower_loop_unroll(parser)?;

        // GLSL syntax compatibility.
        // TODO(fclem): Remove.
        self.lower_argument_qualifiers(parser)?;
        self.lower_gather_component(parser)?;

        // Cleanup to make output more human readable and smaller for runtime.
        self.cleanup_whitespace(parser, false)?;
        self.cleanup_empty_lines(parser)?;
        self.cleanup_line_directives(parser)?;

        Ok(Self::line_directive_prefix(&self.filename) + parser.result_get())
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

            // Lower high level parsing complexity.
            // Merge tokens that can be combined together,
            // remove the token that are unsupported or that are noop.
            // All these steps should be independent.
            self.lower_namesless_parameters(parser);
            self.lower_attribute_sequences(parser)?;
            self.lower_strings_sequences(parser)?;
            self.lower_swizzle_methods(parser);
            self.lower_classes(parser);
            self.lower_noop_keywords(parser);
            self.lower_trailing_comma_in_list(parser);
            self.lower_comma_separated_declarations(parser);
            self.lower_assert(parser, &self.filename)?;
            // Lower implicit members before we remove SRT member from their struct.
            self.lower_implicit_member(parser)?;
            parser.apply_mutations()?;

            self.parse_local_symbols(parser);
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
                if !is_node_function_type(type_enum) {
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

    /// Stops when an error was reported: `if (error_handler.err) { throw ParserException(); }`.
    pub(crate) fn stop_on_error(&self) -> Result<(), ParserException> {
        if self.error_handler.has_error() { Err(ParserException) } else { Ok(()) }
    }

    /// `hash_string`: string hash are outputted inside GLSL and needs to fit 32 bits.
    pub fn hash_string(str_: &str) -> u32 {
        let hash_64 = hash(str_);
        (hash_64 ^ (hash_64 >> 32)) as u32
    }

    /// `get_create_info_placeholder`.
    pub(crate) fn get_create_info_placeholder(name: &str) -> String {
        ["PASS", "BATCH", "GEOMETRY", "SHARED_VARS"]
            .map(|kind| format!("#ifdef CREATE_INFO_RES_{kind}_{name}\nCREATE_INFO_RES_{kind}_{name}\n#endif\n"))
            .concat()
    }

    /// `parse_legacy_create_info`: legacy create info parsing and removing.
    fn parse_legacy_create_info(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_scope(ScopeType::Attributes, |attrs| {
            if attrs.str_with_whitespace() != "[resource_table]" {
                return;
            }
            let type_ = attrs.scope().back().next();
            let struct_keyword = attrs.scope().front().prev();
            if type_ != TokenType::Word || struct_keyword != TokenType::Struct {
                return;
            }
            parser.insert_before(struct_keyword, &Self::get_create_info_placeholder(type_.str()));
            parser.insert_line_number(
                struct_keyword.str_index_start().wrapping_sub(1),
                struct_keyword.line_number(),
                "",
            );
        });

        // The declaration from the macro's name to `end` (inclusive) goes to the metadata.
        let declare = |start: usize, end: usize| {
            let decl = parser.substr_range_inclusive(start, end);
            self.metadata_.borrow_mut().create_infos_declarations.push(decl);
        };
        parser.global_scope().foreach_match("A(..)", |tokens| {
            let variant_name = || tokens[1].scope().front().next().str();
            let start = tokens.front().str_index_start();
            let start_end = tokens.back().str_index_last();
            match tokens[0].str() {
                "CREATE_INFO_VARIANT" => {
                    self.metadata_.borrow_mut().create_infos.push(variant_name().to_owned());
                    let decl = parser.substr_range_inclusive(tokens.front(), tokens.back());
                    self.metadata_.borrow_mut().create_infos_declarations.push(decl);
                    parser.replace((tokens.front(), tokens.back()), &Self::get_create_info_placeholder(variant_name()));
                }
                "GPU_SHADER_CREATE_INFO" => {
                    self.metadata_.borrow_mut().create_infos.push(variant_name().to_owned());
                    let end_tok = "GPU_SHADER_CREATE_END()";
                    let Some(end_pos) = find_from(parser.str(), end_tok, start_end) else {
                        self.report_error(tokens[0], "Missing create info end.");
                        return;
                    };
                    declare(start, end_pos + end_tok.len());
                    parser
                        .replace((start, end_pos + end_tok.len()), &Self::get_create_info_placeholder(variant_name()));
                }
                "GPU_SHADER_NAMED_INTERFACE_INFO" => {
                    let Some(end_pos) = find_from(parser.str(), "GPU_SHADER_NAMED_INTERFACE_END(", start_end) else {
                        self.report_error(tokens[0], "Missing create info end.");
                        return;
                    };
                    let Some(end_pos) = find_from(parser.str(), ")", end_pos) else {
                        self.report_error(tokens[0], "Missing parenthesis at info end.");
                        return;
                    };
                    declare(start, end_pos);
                    parser.erase((start, end_pos));
                }
                "GPU_SHADER_INTERFACE_INFO" => {
                    let end_str = "GPU_SHADER_INTERFACE_END()";
                    let Some(end_pos) = find_from(parser.str(), end_str, start_end) else {
                        self.report_error(tokens[0], "Missing create info end.");
                        return;
                    };
                    declare(start, end_pos + end_str.len());
                    parser.erase((start, end_pos + end_str.len()));
                }
                _ => {}
            }
        });

        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_namesless_parameters_ast`: append a name for nameless argument.
    fn lower_namesless_parameters_ast(&self, parser: &Parser<'_>) {
        for fn_ in parser.root().descendants_of_type::<FuncDecl>() {
            let mut i = 0;
            for arg in fn_.arguments().children_of_type::<FuncArg>() {
                if arg.identifier().is_valid() {
                    continue;
                }
                let arr = arg.array();
                let arg_back = if arg.is_reference() {
                    arg.declarator().reference().back()
                } else if arr.is_valid() {
                    arr.front().prev()
                } else {
                    arg.back()
                };
                parser.replace(
                    (arg_back.str_index_last_no_whitespace() + 1, arg_back.str_index_last()),
                    &format!(" _{i}"),
                );
                i += 1;
            }
        }
    }

    /// `lower_preprocessor_ast`.
    fn lower_preprocessor_ast(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Remove unsupported directives.
        for directive in parser.root().descendants_of_type::<Preprocessor>() {
            let type_ = directive.front().next();
            let remove = match type_.str() {
                "pragma" => matches!(type_.next().str(), "once" | "runtime_generated"),
                "include" => type_.next() == TokenType::String,
                _ => false,
            };
            if remove {
                parser.erase(*directive);
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_swizzle_methods_ast`: support for BLI swizzle syntax. Change C++ swizzle functions into plain swizzle.
    ///
    /// IMPORTANT: This prevent the usage of any method with a swizzle name.
    fn lower_swizzle_methods_ast(&self, parser: &Parser<'_>) {
        for call in parser.root().descendants_of_type::<FuncCall>() {
            let params = call.parameters();
            if call.front().prev() != TokenType::Dot || !params.is_empty() {
                continue;
            }
            let method_name = call.identifier().str();
            let only = |set: &str| method_name.chars().all(|c| set.contains(c));
            if (2..=4).contains(&method_name.len()) && (only("xyzw") || only("rgba")) {
                // `.xyz()` -> `.xyz  `
                parser.erase(*params);
            }
        }
    }

    /// `lower_binary_literals`: support for C++ binary literal syntax for integers.
    fn lower_binary_literals(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_token(TokenType::Number, |tok| {
            let str_ = tok.str();
            if let Some(digits) = str_.strip_prefix("0b").or_else(|| str_.strip_prefix("0B")) {
                // `std::stoll` reads as far as there are digits.
                let digits = digits.trim_end_matches(|c| c != '0' && c != '1');
                let value = i64::from_str_radix(digits, 2).unwrap_or(0);
                let suffix = if str_.ends_with('u') { "u" } else { "" };
                parser
                    .replace((tok.str_index_start(), tok.str_index_last_no_whitespace()), &format!("{value}{suffix}"));
            }
        });
    }

    /// `parse_library_functions_ast`: the `[[node]]` functions, which the material code writer calls by name.
    fn parse_library_functions_ast(&self, parser: &Parser<'_>) -> Result<(), ParserException> {
        use metadata::{ArgumentFormat, FunctionFormat, Qualifier, Type};

        for func in parser.root().children_of_type::<FuncDecl>() {
            if !func.attributes().contains_attr("node") {
                continue;
            }
            if func.return_type().str() != "void" {
                self.report_error(func.return_type().front(), "Expected void return type for node function");
                continue;
            }
            if func.arguments().is_empty() {
                self.report_error(func.identifier().front(), "Expected at least one argument for node function");
                continue;
            }

            let mut fn_ = FunctionFormat { name: func.identifier().str().to_owned(), arguments: Vec::new() };

            for arg in func.arguments().children_of_type::<FuncArg>() {
                if arg.declarator().array().is_valid() {
                    self.report_error(
                        arg.declarator().array().front(),
                        "Array arguments are not supported in node functions.",
                    );
                }

                let type_str = arg.type_().identifier().str();
                let type_ = Type(hash(type_str));
                let mut qualifier = if arg.is_reference() && !arg.is_const() { Qualifier::out } else { Qualifier::in_ };
                if type_ == Type::KernelGlobals || type_ == Type::ShadingData {
                    // They are technically inout, but we declare them at the end of the input list.
                    qualifier = Qualifier::in_;
                }
                if !is_node_function_type(type_) {
                    self.report_error(
                        arg.type_().identifier().front(),
                        &format!("Invalid type for node function '{type_str}'"),
                    );
                }
                fn_.arguments.push(ArgumentFormat { qualifier, type_ });
            }
            self.metadata_.borrow_mut().functions.push(fn_);
        }
        self.stop_on_error()
    }

    /// `parse_draw_debug`.
    fn parse_draw_debug(&self, parser: &Parser<'_>) {
        let skip_drw_debug = matches!(
            self.filename.as_str(),
            "draw_debug_draw.bsl.hh"
                | "draw_debug_infos.hh"
                | "draw_debug_draw_display.bsl.hh"
                | "draw_shader_shared.hh"
        );
        if skip_drw_debug {
            return;
        }
        let mut calls = parser.root().descendants_of_type::<FuncCall>();
        if calls.any(|fn_| fn_.identifier().str().starts_with("drw_debug_")) {
            self.metadata_.borrow_mut().builtins.push(metadata::Builtin::drw_debug);
        }
    }

    /// `lower_pipeline_definition`: for now, just emit good old create info macros.
    fn lower_pipeline_definition(&self, parser: &Parser<'_>, filename: &str) {
        let process_compilation_constants = |mut tok: Token<'_>| {
            let mut create_info_decl = String::new();
            while tok == ',' {
                let struct_name = tok.next();
                let scope = struct_name.next().scope();
                if scope.token_count() == 2 {
                    self.report_error(
                        struct_name,
                        "Empty brace constructor is an error in Pipeline declaration. Either remove it or add \
                         compilation constant values to it.",
                    );
                }
                for pattern in [".A=A", ".A=1"] {
                    scope.foreach_match(pattern, |toks| {
                        let type_ = if toks[3] != TokenType::Number {
                            "bool"
                        } else if toks[3].str().ends_with('u') {
                            "uint"
                        } else {
                            "int"
                        };
                        create_info_decl +=
                            &format!("COMPILATION_CONSTANT({type_}, {}, {})\n", toks[1].str(), toks[3].str());
                    });
                }
                tok = scope.back().next();
            }
            create_info_decl
        };

        let validate_fn_name = |fn_name: Token<'_>| {
            if fn_name == '&' {
                self.report_error(fn_name, "Double function reference, remove '&'");
            } else if fn_name != TokenType::Word {
                self.report_error(fn_name, "Expected function name");
            }
        };

        parser.global_scope().foreach_match("AA(", |tokens| {
            let params = tokens[2].scope();
            let pipeline_name = tokens[1].str();
            let declaration = if tokens[0].str() == "PipelineGraphic" {
                validate_fn_name(params.get(1));
                validate_fn_name(params.get(3));
                let (vertex_fn, fragment_fn) = (params.get(1).str(), params.get(3).str());
                format!(
                    "GPU_SHADER_CREATE_INFO({pipeline_name})\nGRAPHIC_SOURCE(\"{filename}\")\n\
                     VERTEX_FUNCTION(\"{vertex_fn}\")\nFRAGMENT_FUNCTION(\"{fragment_fn}\")\n\
                     ADDITIONAL_INFO({vertex_fn}_infos_)\nADDITIONAL_INFO({fragment_fn}_infos_)\n{}\
                     DO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n",
                    process_compilation_constants(params.get(4))
                )
            } else if tokens[0].str() == "PipelineCompute" {
                validate_fn_name(params.get(1));
                let compute_fn = params.get(1).str();
                format!(
                    "GPU_SHADER_CREATE_INFO({pipeline_name})\nCOMPUTE_SOURCE(\"{filename}\")\n\
                     COMPUTE_FUNCTION(\"{compute_fn}\")\nADDITIONAL_INFO({compute_fn}_infos_)\n{}\
                     DO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n",
                    process_compilation_constants(params.get(2))
                )
            } else {
                return;
            };
            self.metadata_.borrow_mut().create_infos_declarations.push(declaration);
            parser.erase((tokens.front(), params.back().next()));
        });
    }

    /// `lint_reserved_tokens`.
    fn lint_reserved_tokens(&self, parser: &Parser<'_>) {
        const RESERVED_SYMBOLS: &[&str] = &[
            "vec2",
            "vec3",
            "vec4",
            "mat2x2",
            "mat2x3",
            "mat2x4",
            "mat3x2",
            "mat3x3",
            "mat3x4",
            "mat4x2",
            "mat4x3",
            "mat4x4",
            "mat2",
            "mat3",
            "mat4",
            "ivec2",
            "ivec3",
            "ivec4",
            "uvec2",
            "uvec3",
            "uvec4",
            "bvec2",
            "bvec3",
            "bvec4",
            "common",
            "partition",
            "active",
            "typedef",
            "packed",
            "resource",
            "goto",
            "noinline",
            "extern",
            "external",
            "interface",
            "long",
            "fixed",
            "unsigned",
            "superp",
            "input",
            "output",
            "hvec2",
            "hvec3",
            "hvec4",
            "fvec2",
            "fvec3",
            "fvec4",
            "sample",
            "sampler3DRect",
            "filter",
            "cast",
            "row_major",
            "inout",
        ];
        parser.global_scope().foreach_token(TokenType::Word, |tok| {
            if RESERVED_SYMBOLS.contains(&tok.str()) {
                self.report_error(tok, &format!("{} is a reserved token", tok.str()));
            }
        });
    }

    /// `lower_tests`.
    fn lower_tests(&self, parser: &mut Parser<'_>, prefix: &str) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|_, type_, _, _, _, fn_body| {
            if type_.str() != "void" {
                return;
            }
            // Note: Assume any function containing tests are entry points.
            let mut test_id = 0;
            fn_body.foreach_match("A(A,A){..}", |toks| {
                if toks[0].str() != "TEST" {
                    return;
                }
                let test_body = toks[6].scope();
                parser.erase((toks[0], toks[5]));
                test_body.foreach_match("A(..)", |toks| {
                    if toks[0].str().starts_with("EXPECT_") {
                        let line = toks[0].line_number();
                        parser.insert_before(toks[0], &format!("{prefix}out_test[{test_id}] = "));
                        parser.insert_after(toks[4], &format!("; {prefix}out_test[{test_id}].line = {line}"));
                        test_id += 1;
                    }
                });
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_noop_keywords_ast`.
    fn lower_noop_keywords_ast(&self, parser: &Parser<'_>) {
        // inline has no equivalent in GLSL and is making parsing more complicated.
        parser.global_scope().foreach_token(TokenType::Inline, |tok| parser.erase(tok));
        // Erase `public:` and `private:` keywords. Access is checked by C++ compilation.
        for node in parser.root().descendants_of_type::<AccessSpecifier>() {
            parser.erase(*node);
        }
        // Given our code-style, we don't need the disambiguation.
        for node in parser.root().descendants_of_type::<TemplateExplicit>() {
            parser.erase(node.front());
        }
        // Remove `struct`, `class`, `enum`, `union` from type declaration.
        for type_ in parser.root().descendants_of_type::<IdType>() {
            let tok = type_.identifier().front().prev();
            if [TokenType::Struct, TokenType::Class, TokenType::Enum, TokenType::Union].iter().any(|t| tok == *t) {
                parser.erase(tok);
            }
        }
    }

    /// `lower_trailing_comma_in_list_ast`.
    fn lower_trailing_comma_in_list_ast(&self, parser: &Parser<'_>) {
        for decl in parser.root().descendants_of_type::<InitializerList>() {
            if decl.back().prev() == ',' {
                parser.erase(decl.back().prev());
            }
        }
    }

    /// `cleanup_line_directives`.
    fn cleanup_line_directives(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Workaround the foreach_match not matching overlapping patterns.
        let directive_follows = |last: Token<'_>| {
            let next = last.next();
            next == '#' && next.next() == TokenType::Word && next.next().next() == TokenType::Number
        };

        parser.global_scope().foreach_match_with_preprocessor("#A1", |toks| {
            // Do not process directives with filenames.
            if toks[1].str() != "line" || toks[2].next() == TokenType::String {
                return;
            }
            if directive_follows(toks.back()) {
                parser.replace((toks[0].line_start(), toks[0].line_end() + 1), "");
            }
        });
        parser.apply_mutations()?;

        parser.global_scope().foreach_match_with_preprocessor("#A1#A", |toks| {
            if toks[1].str() == "line" && directive_follows(toks.back()) {
                parser.replace((toks[0].line_start(), toks[0].line_end() + 1), "");
            }
        });
        parser.apply_mutations()?;

        parser.global_scope().foreach_match_with_preprocessor("#A1", |toks| {
            // Do not process directives with filenames.
            if toks[1].str() != "line" || toks[2].next() == TokenType::String {
                return;
            }
            let line = toks[0].line_number() as i64;
            let value = leading_number(toks[2].str());

            let prev = toks[0].prev();
            let next = toks[2].next();
            // True if the directive splits a logical line and the parts do not overlap.
            if prev.line_number() as i64 == value {
                // Backtrack to find the first token of the previous line.
                let mut first_on_prev_line = prev;
                let mut peek = first_on_prev_line.prev();
                while peek.is_valid() && !peek.str_with_whitespace().contains('\n') {
                    first_on_prev_line = peek;
                    peek = first_on_prev_line.prev();
                }

                // Check if the previous line is a preprocessor directive.
                let is_prev_directive = first_on_prev_line.is_valid() && first_on_prev_line == '#';

                // Only merge if the previous line is NOT a preprocessor directive.
                if !is_prev_directive {
                    let prev_end_col = prev.char_number() + prev.str().len();
                    let next_start_col = next.char_number();

                    if prev_end_col < next_start_col {
                        parser.replace(
                            (prev.str_index_last_no_whitespace() + 1, next.str_index_start().wrapping_sub(1)),
                            &" ".repeat(next_start_col - prev_end_col),
                        );
                        return;
                    }
                }
            }
            // True if directive is noop.
            if line == value {
                parser.replace((toks[0].line_start(), toks[0].line_end() + 1), "");
            }
            // True if directive is not better than 1 newline.
            if line == value - 1 {
                parser.replace((toks[0].line_start(), toks[0].line_end()), "");
            }
            // True if directive is not better than 2 newline.
            if line == value - 2 {
                parser.replace((toks[0].line_start(), toks[0].line_end()), "\n");
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `cleanup_empty_lines`: successive mutations can introduce a lot of unneeded blank lines.
    fn cleanup_empty_lines(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        {
            let str_ = parser.str();
            let mut from = 0;
            while let Some(sequence_start) = find_from(str_, "\n\n\n", from) {
                let rest = str_.as_bytes().iter().skip(sequence_start);
                let Some(sequence_end) = rest.clone().position(|b| *b != b'\n').map(|i| i + sequence_start) else {
                    break;
                };
                let line = utils::line_number(str_, sequence_end);
                parser.replace((sequence_start + 2, sequence_end - 1), &format!("#line {line}\n"));
                from = sequence_end + 1;
            }
        }
        parser.apply_mutations()?;
        {
            let str_ = parser.str();
            let mut from = 0;
            while let Some(sequence_end) = find_from(str_, "\n\n#line ", from) {
                let before = str_.as_bytes().iter().take(sequence_end + 1);
                let sequence_start = before.clone().rposition(|b| *b != b'\n').map_or(0, |i| i + 1);
                parser.replace((sequence_start, sequence_end), "");
                from = sequence_end + 1;
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_reference_arguments`.
    fn lower_reference_arguments(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        let add_mutation = |type_: Token<'_>, arg_name: Token<'_>, last_tok: Token<'_>| {
            if type_.prev() == TokenType::Const {
                parser.replace((type_.prev(), last_tok), &format!("{} {}", type_.str(), arg_name.str()));
            } else {
                parser.replace((type_, last_tok), &format!("inout {} {}", type_.str(), arg_name.str()));
            }
        };
        parser.global_scope().foreach_scope(ScopeType::FunctionArgs, |scope| {
            scope.foreach_match("A(&A)", |toks| add_mutation(toks[0], toks[3], toks[4]));
            scope.foreach_match("A&A", |toks| add_mutation(toks[0], toks[2], toks[2]));
            scope.foreach_match("A&T", |toks| add_mutation(toks[0], toks[2], toks[2]));
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_argument_qualifiers`. To be run after `lower_reference_arguments()`.
    fn lower_argument_qualifiers(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_match("AAA", |toks| {
            if toks[0].scope().type_() == ScopeType::Preprocessor {
                // Don't mutate the actual implementation.
                return;
            }
            if toks[0].str() == "inout" || toks[0].str() == "out" {
                parser.replace(toks[0], "_ref(");
                parser.insert_after(toks[1], ",");
                parser.insert_after(toks[2], ")");
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_gather_component`.
    fn lower_gather_component(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_match("A(..)", |toks| {
            if toks[0].scope().type_() == ScopeType::Preprocessor {
                // Don't mutate the actual implementation.
                return;
            }
            let component = toks.back().prev();
            // Assume that if there is a number at the end of argument list, it is the component id.
            if toks[0].str() == "textureGather"
                && component == TokenType::Number
                && component.prev() == TokenType::Comma
            {
                parser.insert_after(toks[0], component.str());
                parser.erase((component.prev(), component));
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `convert_info`.
    fn convert_info(&self) -> ConvertResult {
        *self.metadata_.borrow_mut() = metadata::Source::default();
        let str_ = self.remove_comments(&self.source_);
        self.run_steps(LexerFn::FullLexer, ParserFn::FullParser, |parser| {
            parser.set_str(&str_)?;

            self.disabled_code_mutation(parser, false)?;
            // Legacy GLSL compat.
            self.threadgroup_variables_parse_and_remove(parser)?;
            self.parse_builtins_parser(parser, &self.filename)?;
            // Preprocessor directive parsing & linting.
            self.lint_pragma_once(parser, &self.filename);
            self.parse_pragma_runtime_generated(parser);
            self.parse_includes(parser)?;
            self.parse_defines(parser);
            self.parse_legacy_create_info(parser)?;

            self.lower_preprocessor(parser)?;

            // Cleanup to make output more human readable and smaller for runtime.
            self.cleanup_whitespace(parser, false)?;
            self.cleanup_empty_lines(parser)?;
            self.cleanup_line_directives(parser)
        })
    }

    /// The `try` block of a chain of steps: its text, or the state it stopped in, for inspection.
    fn run_steps(
        &self,
        lexer_fn: LexerFn,
        parser_fn: ParserFn,
        steps: impl FnOnce(&mut Parser<'_>) -> Result<(), ParserException>,
    ) -> ConvertResult {
        let Ok(mut parser) = IntermediateForm::new_empty(lexer_fn, parser_fn, &self.error_handler) else {
            return self.result(String::new());
        };
        // Output the current source state for inspection after an error.
        let _ = steps(&mut parser);
        let text = parser.result_get().to_owned();
        self.result(text)
    }

    /// `convert_glsl`: Python's GLSL.
    fn convert_glsl(&self) -> ConvertResult {
        *self.metadata_.borrow_mut() = metadata::Source::default();
        let str_ = self.remove_comments(&self.source_);
        // Return early so that a malformed comment is reported as a compilation error.
        if self.error_handler.has_error() {
            return self.result(str_);
        }
        let cleaned = self.run_steps(LexerFn::SimpleLexer, ParserFn::DummyParser, |parser| {
            parser.language = Language::GLSL;
            parser.set_str(&str_)?;
            // Remove trailing white space as they make the subsequent transformation much slower.
            self.cleanup_whitespace(parser, false)
        });
        let steps = |str_: &str| -> Result<String, ParserException> {
            let str_ = self.dummy_parsed(str_, |parser| self.threadgroup_variables_parse_and_remove(parser))?;
            self.parse_builtins(&str_, &self.filename, true);
            // The original also changes matrix constructors, on Apple hardware only.
            self.inject_glsl_macros(&str_)
        };
        match steps(&cleaned.0) {
            Ok(text) => self.result(text),
            Err(ParserException) => self.result(cleaned.0),
        }
    }

    /// The end of `convert_glsl` and `convert_msl`: the macros around arguments and arrays, and the first line.
    fn inject_glsl_macros(&self, str_: &str) -> Result<String, ParserException> {
        let str_ = self.dummy_parsed(str_, |parser| {
            Self::argument_decorator_macro_injection(parser);
            Ok(())
        })?;
        let str_ = self.dummy_parsed(&str_, |parser| {
            Self::array_constructor_macro_injection(parser);
            Ok(())
        })?;
        Ok(Self::line_directive_prefix(&self.filename) + &str_)
    }

    /// A step on a text of its own: `IntermediateForm<FullLexer, DummyParser> parser(str, error_handler)`.
    fn dummy_parsed(
        &self,
        str_: &str,
        step: impl FnOnce(&mut Parser<'_>) -> Result<(), ParserException>,
    ) -> Result<String, ParserException> {
        let mut parser = IntermediateForm::new(LexerFn::FullLexer, ParserFn::DummyParser, str_, &self.error_handler)?;
        step(&mut parser)?;
        Ok(parser.result_get().to_owned())
    }

    /// `argument_decorator_macro_injection`.
    fn argument_decorator_macro_injection(parser: &Parser<'_>) {
        // Example: `out float foo` > `out float _out_sta foo _out_end`
        parser.global_scope().foreach_match("AAA", |t| {
            let qualifier = t[0].str();
            if matches!(qualifier, "out" | "inout" | "in" | "shared") {
                parser.insert_after(t[1], &format!(" _{qualifier}_sta "));
                parser.insert_after(t[2], &format!(" _{qualifier}_end "));
            }
        });
    }

    /// `array_constructor_macro_injection`.
    fn array_constructor_macro_injection(parser: &Parser<'_>) {
        parser.global_scope().foreach_match("=A[", |toks| {
            let array_len_start = toks.back();
            let array_len_end = array_len_start.find_next(TokenType::SquareClose);
            if array_len_end.is_valid() {
                let type_ = toks[1];
                let array_start = array_len_end.next();
                if array_start == '(' {
                    parser.insert_before(type_, " ARRAY_T(");
                    parser.replace((array_len_start, array_len_end), ") ");
                    parser.insert_before(array_start, "ARRAY_V");
                }
            }
        });
    }

    /// `convert_bsl`: the newer compiler.
    fn convert_bsl(&self) -> ConvertResult {
        *self.metadata_.borrow_mut() = metadata::Source::default();

        let str_ = self.remove_comments(&self.source_);
        // Add source file line directive first so that error lines are correct. Define `BSL_530` macro for this file
        // only. Needed for compatibility with old BSL version?
        let str_ = format!("#define BSL_530\n{}{str_}\n#undef BSL_530\n", Self::line_directive_prefix(&self.filename));

        let Ok(mut parser) = self.new_parser() else { return self.result(String::new()) };
        // Output the current source state for inspection after an error.
        let _ = self.convert_bsl_steps(&mut parser, &str_);
        let text = parser.result_get().to_owned();
        self.result(text)
    }

    /// The `try` block of `convert_bsl`.
    fn convert_bsl_steps(&self, parser: &mut Parser<'_>, str_: &str) -> Result<(), ParserException> {
        let processors = Arena::default();
        let parsers = Arena::default();
        let sources = SourceManager { processors: &processors, parsers: &parsers, include_id: Cell::new(0) };

        // Init builtin parser to add builtin symbols.
        let mut builtin_parser = self.new_parser()?;
        builtin_parser.language = Language::BSL;
        builtin_parser.set_str("#line 1 \"builtin\"\n#error This should not be emitted\n")?;
        builtin_parser.include_id = sources.include_id_get();
        // Init symbol table and add builtin symbols.
        let mut symbols = SymbolTable::new(&builtin_parser);

        // Allow CPP grammar until we remove #ifndef GPU_SHADER blocks.
        parser.language = Language::CPP;
        parser.set_str(str_)?;

        self.disabled_code_mutation(parser, true)?;
        // Preprocessor directive parsing & linting.
        self.lint_pragma_once(parser, &self.filename);
        self.parse_pragma_runtime_generated(parser);
        self.parse_includes(parser)?;
        self.parse_defines(parser);
        self.lower_tests(parser, "srt.")?;

        parser.only_apply_mutations();

        let mut visited_files = Vec::new();
        let scanned = self.scan_external_symbols(&sources, &mut symbols, &mut visited_files);
        self.metadata_.borrow_mut().visited_files = visited_files;
        scanned?;

        parser.include_id = sources.include_id_get();

        parser.language = Language::BSL;
        parser.parse()?;

        self.parse_draw_debug(parser);
        self.parse_library_functions_ast(parser)?;
        self.lower_preprocessor_ast(parser)?;

        // Lower high level parsing complexity. Merge tokens that can be combined together, remove the token that are
        // unsupported or that are noop. All these steps should be independent.
        self.lower_namesless_parameters_ast(parser);
        self.lower_attribute_sequences_ast(parser);
        self.lower_strings_sequences(parser)?;
        self.lower_swizzle_methods_ast(parser);
        self.lower_binary_literals(parser);
        self.lower_noop_keywords_ast(parser);
        self.lower_trailing_comma_in_list_ast(parser);
        self.lower_assert_ast(parser, &self.filename)?;
        self.lower_this_keyword(parser);
        parser.apply_mutations()?;

        // Lower string, assert, printf.
        self.lower_strings(parser)?;
        self.lower_printf(parser)?;

        // Linting phase. Detect valid syntax with invalid usage.
        self.lint_reserved_tokens(parser);
        self.lint_attributes_ast(parser);

        // Legacy. To remove.
        self.lower_srt_accessor_templates_ast(parser)?;
        self.lower_union_accessor_templates_ast(parser)?;

        let str_ = {
            let parser = &*parser;
            symbols.parse(parser.root(), &self.error_handler)?;
            self.lower_bsl_to_il(parser, &mut symbols)?
        };
        parser.set_str(&str_)?;
        // Lower SRT and Interfaces.
        self.lower_pipeline_definition(parser, &self.filename);
        // Lower class methods.
        self.lower_method_forward_declaration(parser)?;
        self.lower_union_setters(parser)?;
        self.lower_bitfield_setters(parser)?;
        self.lower_method_calls(parser, false)?;
        // Needs to be last.
        self.lower_resource_macro_placeholder_ast(parser);
        self.lower_constructors(parser)?;

        parser.language = Language::IL;
        parser.apply_mutations()?;

        // GLSL syntax compatibility.
        self.lower_reference_arguments(parser)?;
        self.lower_argument_qualifiers(parser)?;
        self.lower_gather_component(parser)?;

        // Cleanup to make output more human readable and smaller for runtime.
        self.cleanup_whitespace(parser, true)?;
        self.cleanup_empty_lines(parser)?;
        self.cleanup_line_directives(parser)
    }

    /// `scan_external_symbols`: the symbols of every included file, each file read once, the deepest first.
    fn scan_external_symbols<'a, 'e: 'a>(
        &self,
        sources: &SourceManager<'a, 'e>,
        symbols: &mut SymbolTable<'a>,
        visited_files: &mut Vec<String>,
    ) -> Result<(), ParserException> {
        let dependencies = self.metadata_.borrow().dependencies.clone();
        for dep in dependencies {
            let file = self.file_list_.iter().find(|file| file.rsplit('/').next() == Some(dep.as_str()));
            let Some(file) = file else {
                self.report_error_at(0, 0, "", &format!("Error: Included file not found {dep}"));
                return Err(ParserException);
            };
            if visited_files.contains(file) {
                continue;
            }
            visited_files.push(file.clone());

            let Ok(bytes) = std::fs::read(file) else {
                self.report_error_at(0, 0, "", &format!("Error: Could not open file {file}"));
                return Err(ParserException);
            };
            let processor = sources.processors.alloc(SourceProcessor::with_files(
                &utils::text_mode(&bytes),
                file,
                language_from_filename(file),
                Arc::clone(&self.file_list_),
            ));
            // Recursive. A failed parsing alone is no error here: it is reported when the file itself is compiled.
            let _ = processor.parse_external_symbols(sources, symbols, visited_files);

            // If an error occur, cancel everything and let the error bubble up.
            if let Some(err) = processor.error_handler.error() {
                *self.error_handler.err.borrow_mut() = Some(err);
                return Err(ParserException);
            }
        }
        Ok(())
    }

    /// `parse_include_and_symbols(SourceManager &, bsl::SymbolTable &, vector<string> &)`.
    fn parse_external_symbols<'a, 'e: 'a>(
        &'e self,
        sources: &SourceManager<'a, 'e>,
        symbols: &mut SymbolTable<'a>,
        visited_files: &mut Vec<String>,
    ) -> Result<(), ParserException> {
        // Add source file line directive first so that error lines are correct.
        let str_ = Self::line_directive_prefix(&self.filename) + &self.remove_comments(&self.source_);

        let mut parser = self.new_parser()?;
        parser.set_str(&str_)?;
        self.disabled_code_mutation(&mut parser, true)?;
        self.parse_pragma_runtime_generated(&parser);
        self.parse_includes(&mut parser)?;

        if self.language_ == Language::INFO {
            return Ok(());
        }

        if self.language_ == Language::GLSL || self.language_ == Language::BLENDER_GLSL {
            parser.global_scope().foreach_match("A(A)", |toks| {
                if matches!(
                    toks[0].str(),
                    "SHADER_LIBRARY_CREATE_INFO"
                        | "VERTEX_SHADER_CREATE_INFO"
                        | "FRAGMENT_SHADER_CREATE_INFO"
                        | "COMPUTE_SHADER_CREATE_INFO"
                ) {
                    let next = toks.back().next();
                    parser.erase((toks.front(), if next == ';' { next } else { toks.back() }));
                }
            });
        }

        parser.apply_mutations()?;

        self.lower_preprocessor(&mut parser)?;

        parser.language = Language::BSL;
        parser.only_apply_mutations();
        parser.parse()?;

        self.lower_namesless_parameters_ast(&parser);
        self.lower_attribute_sequences_ast(&parser);

        parser.apply_mutations()?;

        self.scan_external_symbols(sources, symbols, visited_files)?;

        parser.include_id = sources.include_id_get();

        // Legacy. To remove.
        self.lower_srt_accessor_templates_ast(&mut parser)?;
        self.lower_union_accessor_templates_ast(&mut parser)?;

        let parser = sources.parsers.alloc(parser);
        symbols.parse(parser.root(), &self.error_handler)
    }
}
