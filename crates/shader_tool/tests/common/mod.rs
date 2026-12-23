// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/shader_tool_testing.hh (v5.3.1).

//! What the original's tests share. Each test file uses a part of it.
#![allow(dead_code)]

use shader_tool::enums::Language;
use shader_tool::metadata;

pub struct Result {
    /// Resulting Intermediate Language source.
    pub source: String,
    /// Parsed metadata.
    pub metadata: metadata::Source,
    /// Error or empty string.
    pub error: String,
}

/// `SourceProcessor(str, "test.bsl", language, {}).convert()`, the message for its error.
// seam: convert, waits for processor.rs (`SourceProcessor`). Until then every call is an error, and the tests that
// call it are ignored.
fn convert(_str: &str, _language: Language) -> Result {
    Result {
        source: String::new(),
        metadata: metadata::Source::default(),
        error: "not ported: SourceProcessor::convert (processor.cc)".to_string(),
    }
}

/// The lines the processor puts around the source, taken off again.
fn strip(result: &str, str_: &str, language: Language) -> String {
    let after_line = |text: &'_ str| text.find('\n').map_or(0, |pos| pos + 1);
    // Strip first line directive.
    let mut result = result.get(after_line(result)..).unwrap_or("");
    if language == Language::BSL {
        // Skip BSL_530 define.
        result = result.get(after_line(result)..).unwrap_or("");
        if let Some((source, _)) = result.rsplit_once("#undef BSL_530") {
            result = source;
        }
        if result.len() > 2 {
            // Avoid updating test for trailing white-space.
            if result.ends_with("\n\n") {
                result = result.strip_suffix('\n').unwrap_or(result);
            }
            if result.ends_with('\n') && !str_.ends_with('\n') {
                result = result.strip_suffix('\n').unwrap_or(result);
            }
        }
    }
    result.to_string()
}

/// The original's default language is `Language::BLENDER_GLSL`.
pub fn process_test_string(str_: &str, language: Language) -> Result {
    let result = convert(str_, language);
    Result { source: strip(&result.source, str_, language), ..result }
}

/// Process a test string inside a wrapper function.
pub fn process_test_local(str_: &str, language: Language) -> Result {
    let prefix = "void wrapper_func() {";
    let suffix = "\n}";
    let result = process_test_string(&format!("{prefix}{str_}{suffix}"), language);
    let end = result.source.len().saturating_sub(suffix.len());
    let mut source = result.source.get(prefix.len()..end).unwrap_or("");
    if source.starts_with("\n\n") {
        // For compatibility with results set before the refactor.
        source = source.strip_prefix('\n').unwrap_or(source);
    }
    Result { source: source.to_string(), ..result }
}
