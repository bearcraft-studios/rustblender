// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/parser_test.cc (v5.3.1).

mod common;

use common::process_test_string;
use shader_tool::enums::Language;
use shader_tool::intermediate::IntermediateForm;
use shader_tool::token::Token;
use shader_tool::token_stream::{LexerFn, ParserFn};
use shader_tool::utils::ErrorHandler;

/// `IntermediateForm<FullLexer, FullParser>`.
fn parser<'e>(input: &str, err_handler: &'e ErrorHandler) -> IntermediateForm<'e> {
    form(ParserFn::FullParser, input, err_handler)
}

/// `IntermediateForm<FullLexer, DummyParser>`.
fn lexer<'e>(input: &str, err_handler: &'e ErrorHandler) -> IntermediateForm<'e> {
    form(ParserFn::DummyParser, input, err_handler)
}

#[allow(clippy::panic)]
fn form<'e>(parser_fn: ParserFn, input: &str, err_handler: &'e ErrorHandler) -> IntermediateForm<'e> {
    match IntermediateForm::new(LexerFn::FullLexer, parser_fn, input, err_handler) {
        Ok(form) => form,
        Err(_) => panic!("{:?}", err_handler.error()),
    }
}

// The original's one test `Parser` is cut in two here: what needs the lexer alone, and what needs the grammar.

#[test]
fn parser_lexer_only() {
    let err_handler = ErrorHandler::default();

    {
        let input = r#"
1;
1.0;
2e10;
2e10f;
2.e10f;
2.0e-1f;
2.0e-1;
2.0e-1f;
0xFF;
0xFFu;
0+8;
"#;
        let expect = r#"
1;1;1;1;1;1;1;1;1;1;1+1;"#;
        assert_eq!(lexer(input, &err_handler).token_types_str(), expect);
    }
    {
        let input = r#"
template<typename F>;
template<test<>>;
template<>;
template test<1, 2>;
a << b;
a >> b;
a >= b;
a == b;
a <= b;
a <<= b;
a >>= b;
"#;
        let expect = r#"
t<BA>;t<A<>>;t<>;tA<1,1>;AwA;AWA;AGA;AEA;ALA;A5A;A6A;"#;
        assert_eq!(lexer(input, &err_handler).token_types_str(), expect);
    }
    {
        let input = r#"
struct T {
    int t = 1;
};
class B {
    T t;
};
"#;
        let expect = r#"
sA{AA=1;};SA{AA;};"#;
        assert_eq!(lexer(input, &err_handler).token_types_str(), expect);
    }
    {
        let input = r#"
a /* Comment */
//
a
/* //
*/
a
// a
a
"#;
        let expect = r#"
AZZAZAZA"#;
        assert_eq!(lexer(input, &err_handler).token_types_str(), expect);
    }
    {
        let input = r#"
void f(int t = 0) {
  int i = 0, u = 2, v = {1.0f};
  {
    v = i = u, v++;
    if (v == i) {
      return;
    }
  }
}
"#;
        let expect = r#"
AA(AA=1){AA=1,A=1,A={1};{A=A=A,AP;i(AEA){r;}}}"#;
        assert_eq!(lexer(input, &err_handler).token_types_str(), expect);
    }
}

#[test]
fn parser_scopes() {
    let err_handler = ErrorHandler::default();

    {
        let input = r#"
[[a(0,1,b), c, d(t)]]
"#;
        let expect = r#"
[[A(1,1,A),A,A(A)]]"#;
        let scopes = r#"GABbcmmmbbcm"#;
        assert_eq!(parser(input, &err_handler).token_types_str(), expect);
        assert_eq!(parser(input, &err_handler).scope_types_str(), scopes);
    }
    {
        let input = r#"
namespace T {}
namespace T::U::V {}
"#;
        let expect = r#"
nA{}nA::A::A{}"#;
        let expect_scopes = r#"GNN"#;
        assert_eq!(parser(input, &err_handler).token_types_str(), expect);
        assert_eq!(parser(input, &err_handler).scope_types_str(), expect_scopes);
    }
    {
        let mut parser = parser("float i;", &err_handler);
        parser.insert_after(Token::new(&parser, 0), "A ");
        parser.insert_after(Token::new(&parser, 0), "B  ");
        assert_eq!(parser.result_get(), "float A B  i;");
    }
    {
        let input = r#"
A
#line 100
B
"#;
        let parser = parser(input, &err_handler);
        let expect = r#"
A#A1A"#;
        assert_eq!(parser.token_types_str(), expect);

        let a = Token::new(&parser, 1);
        let b = Token::new(&parser, 5);

        assert_eq!(a.str(), "A");
        assert_eq!(b.str(), "B");
        assert_eq!(a.line_number(), 2);
        assert_eq!(b.line_number(), 100);
    }
    {
        let input = r#"
const bool foo;
[[a]] int bar[0];
"#;

        let expect = r#"
match(, const, bool, , foo, , ;)
match([a], , int, , bar, [0], ;)
"#;

        let parser = parser(input, &err_handler);

        let mut result = "\n".to_string();
        parser.global_scope().foreach_declaration(
            |attributes, const_tok, type_, template_scope, name, array, decl_end| {
                result += "match(";
                result += &format!("{}, ", attributes.str());
                result += &format!("{}, ", const_tok.str());
                result += &format!("{}, ", type_.str());
                result += &format!("{}, ", template_scope.str());
                result += &format!("{}, ", name.str());
                result += &format!("{}, ", array.str());
                result += &format!("{})\n", decl_end.str());
            },
        );

        assert_eq!(expect, result);
    }
}

#[test]
#[ignore = "seam: common::convert waits for processor.rs"]
fn cleanup() {
    let input = r#"
#line 2
int b = 0;

#if 0

int a = 1;
#elif 1
#line 321
#line 321
int a = 0;
#endif
"#;
    let expect = r#"
int b = 0;

#if 0
#elif 1
#line 321
int a = 0;
#endif
"#;
    let result = process_test_string(input, Language::BLENDER_GLSL);
    assert_eq!(result.source, expect);
    assert_eq!(result.error, "");
}

#[test]
#[ignore = "seam: common::convert waits for processor.rs"]
fn comments() {
    // A multi-line comment opener inside a single-line comment must be ignored (see #166395).
    {
        let input = r#"
float a = 1.0; //* comment
float b = 2.0; // textures/*.png
float c = 3.0; /* block // comment */
"#;
        let expect = r#"
float a = 1.0;
float b = 2.0;
float c = 3.0;
"#;
        let result = process_test_string(input, Language::GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    // A malformed comment must be reported as an error instead of throwing.
    {
        let input = r#"
float a = 1.0; /* never closed
"#;
        let result = process_test_string(input, Language::GLSL);
        assert_eq!(result.error, "Malformed multi-line comment.");
    }
}
