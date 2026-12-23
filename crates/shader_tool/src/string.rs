// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/string.cc (v5.3.1).

//! String literals, `assert` and `printf`.

use crate::ast::FuncCall;
use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::metadata;
use crate::processor::{Parser, SourceProcessor};

impl SourceProcessor {
    /// `lower_strings_sequences`: neighboring string literals become one.
    pub(crate) fn lower_strings_sequences(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        loop {
            parser.global_scope().foreach_match("\"\"", |tokens| {
                let first = tokens[0].str();
                let second = tokens[1].str();
                let between = parser.substr_range_inclusive(
                    tokens[0].str_index_last_no_whitespace() + 1,
                    tokens[1].str_index_start().wrapping_sub(1),
                );
                let trailing = parser
                    .substr_range_inclusive(tokens[1].str_index_last_no_whitespace() + 1, tokens[1].str_index_last());
                let first = first.get(..first.len().saturating_sub(1)).unwrap_or("");
                let merged = format!("{first}{}{between}{trailing}", second.get(1..).unwrap_or(""));
                parser.replace_try((tokens[0], tokens[1]), &merged);
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `lower_assert`. Turn assert into a printf.
    ///
    /// Only with `WITH_GPU_SHADER_ASSERT`, which release builds do not set: they erase the call.
    pub(crate) fn lower_assert(&self, parser: &mut Parser<'_>, _filename: &str) -> Result<(), ParserException> {
        parser.global_scope().foreach_match("A(..)", |tokens| {
            if tokens[0].str() == "assert" {
                parser.replace((tokens[0], tokens[4]), "");
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_assert_ast`. Turn assert into a printf.
    ///
    /// Only with `WITH_GPU_SHADER_ASSERT`, which release builds do not set: they erase the call.
    pub(crate) fn lower_assert_ast(&self, parser: &mut Parser<'_>, _filename: &str) -> Result<(), ParserException> {
        for call in parser.root().descendants_of_type::<FuncCall>() {
            if call.identifier().str() == "assert" {
                parser.replace(*call, "");
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_strings`: replace string literals by their hash and store the original string in the file metadata.
    pub(crate) fn lower_strings(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_token(TokenType::String, |token| {
            if token.scope().type_() == ScopeType::Preprocessor {
                return;
            }
            let hash = Self::hash_string(token.str());
            let format = metadata::PrintfFormat { hash, format: token.str().to_owned() };
            self.metadata_.borrow_mut().printf_formats.push(format);
            parser.replace_keep_whitespace(token, &format!("string_t({hash}u)"));
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_printf`: change printf calls to "recursive" call to implementation functions.
    /// This allows to emulate the variadic arguments of printf.
    pub(crate) fn lower_printf(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        let mut has_printf = false;
        parser.global_scope().foreach_match("A(..)", |tokens| {
            if tokens[0].str() != "printf" {
                return;
            }
            has_printf = true;

            let mut arg_count = 0;
            tokens[1].scope().foreach_scope(ScopeType::FunctionParam, |_| arg_count += 1);

            let mut unrolled = format!("print_start({arg_count}u)");
            tokens[1].scope().foreach_scope(ScopeType::FunctionParam, |attribute| {
                unrolled = format!("print_data({unrolled}, {})", attribute.str());
            });

            parser.replace((tokens.front(), tokens.back()), &unrolled);
        });
        parser.apply_mutations()?;

        if has_printf {
            self.metadata_.borrow_mut().builtins.push(metadata::Builtin::printf);
        }
        Ok(())
    }
}
