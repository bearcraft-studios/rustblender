// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/metadata_test.cc (v5.3.1).

//! The metadata text.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod common;

use common::process_test_string;
use shader_tool::enums::Language;

#[test]
fn include() {
    {
        let input = r#"
#include "a.hh"
#include "b.glsl"
#if 0
#  include "c.hh"
#else
#  include "d.hh"
#endif
#if !defined(GPU_SHADER)
#  include "e.hh"
#endif
"#;
        let expect = r#"static void test(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {
  source.add_dependency("a.hh");
  source.add_dependency("b.glsl");
  source.add_dependency("d.hh");
  UNUSED_VARS(source, g_functions, g_formats);
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(expect, result.metadata.serialize("test"));
        assert_eq!(result.error, "");
    }
}
