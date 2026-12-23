// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/grammar_test.cc (v5.3.1).

//! Tests of the grammar of the newer compiler (`bsl/grammar.cc`), then a few of our own on the tree it builds.

use shader_tool::ast::{LocalScope, Node, NodeType};
use shader_tool::token_stream::{LexerFn, Parser, ParserFn};
use shader_tool::utils::ErrorHandler;

struct TestParser {
    err_handler: ErrorHandler,
    parser: Parser,
}

impl TestParser {
    /// The steps of the original's `IntermediateForm::set_str` for BSL.
    // Waits for: `IntermediateForm` (intermediate.hh), which then makes these three calls itself.
    fn new(src: &str) -> Self {
        let err_handler = ErrorHandler::default();
        let mut parser = Parser::new(LexerFn::FullLexer, ParserFn::FullParser);
        parser.lexical_analysis(src);
        parser.semantic_analysis(&err_handler);
        parser.parse_bsl(&err_handler);
        TestParser { err_handler, parser }
    }

    fn error(&self) -> String {
        self.err_handler.error().map_or(String::new(), |err| err.message)
    }

    fn root(&self) -> LocalScope<'_> {
        self.parser.root()
    }
}

#[test]
fn empty_translation_unit() {
    let parser = TestParser::new("   \n\n   ");
    assert_eq!(parser.error(), "");

    assert!(parser.root().is_valid());
}

#[test]
fn preprocessor_directives() {
    let parser =
        TestParser::new(concat!("#define MY_MACRO 1\n", "#ifndef TEST\n", "#define TEST_VAL 2.0\n", "#endif\n",));
    assert_eq!(parser.error(), "");
}

#[test]
fn namespace_declarations() {
    let parser = TestParser::new(concat!("namespace blender::gpu::shader {\n", "  struct InnerStruct {};\n", "}",));
    assert_eq!(parser.error(), "");
}

#[test]
fn using_statements() {
    let parser = TestParser::new(concat!("using namespace blender::gpu;\n", "using MyType = other::Namespace::Type;",));
    assert_eq!(parser.error(), "");
}

#[test]
fn standard_struct_declaration() {
    let parser = TestParser::new(concat!("struct MyStruct {\n", "  int field_a;\n", "  float field_b;\n", "};",));
    assert_eq!(parser.error(), "");
}

#[test]
fn struct_with_access_specifiers() {
    let parser = TestParser::new(concat!(
        "class MyClass {\n",
        " public:\n",
        "  int public_var;\n",
        " private:\n",
        "  float private_var;\n",
        "};",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn member_keywords_and_attributes() {
    // Verifies C++ / explicit host-shared patterns allowed by the grammar
    let parser = TestParser::new(concat!(
        "struct HostShared {\n",
        "  static const int constant_val = 42;\n",
        "  constexpr float pi = 3.14159;\n",
        "};",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn pipeline_declarations() {
    let parser = TestParser::new(concat!(
        "PipelineGraphic MyGraphicsPipeline(int sub_pass, float scale);\n",
        "PipelineCompute MyComputePipeline(int work_groups);",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn template_declarations_and_instantiations() {
    let parser = TestParser::new(concat!(
        "template <typename T, int N>\n",
        "struct BufferArray {\n",
        "  T data[N];\n",
        "};\n",
        "template struct BufferArray<float, 4>;",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn function_declarations_and_definitions() {
    let parser = TestParser::new(concat!(
        "void compute_data(const int input, float &output) {\n",
        "  output = float(input) * 2.0;\n",
        "}",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn conditional_statements() {
    let parser = TestParser::new(concat!(
        "void check_value(int x) {\n",
        "  if constexpr (true) {\n",
        "    x += 1;\n",
        "  } else if (x == 0) {\n",
        "    x = -1;\n",
        "  } else {\n",
        "    x = 0;\n",
        "  }\n",
        "}",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn loop_constructs() {
    let parser = TestParser::new(concat!(
        "void loops() {\n",
        "  for (int i = 0; i < 10; i++) { break; }\n",
        "  while (false) { continue; }\n",
        "  do { int x = 0; } while (false);\n",
        "}",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn switch_case_parsing() {
    let parser = TestParser::new(concat!(
        "void handle_switch(int val) {\n",
        "  switch(val) {\n",
        "    case 1:\n",
        "      return;\n",
        "    case -2:\n",
        "      break;\n",
        "    default:\n",
        "      break;\n",
        "  }\n",
        "}",
    ));
    assert_eq!(parser.error(), "");
}

#[test]
fn attributes() {
    let parser = TestParser::new("[[nodiscard]] int structural_func();");
    assert_eq!(parser.error(), "");

    let unsupported = TestParser::new("[[vendor::attribute(1, 2)]] int structural_func();");
    assert_eq!(unsupported.error(), "Unexpected token \":\", expected attribute");
}

#[test]
fn enum_() {
    {
        let parser =
            TestParser::new(concat!("enum class Color : int {\n", "  Red = 0,\n", "  Green = 1,\n", "  Blue\n", "};",));
        assert_eq!(parser.error(), "");
    }
    {
        let parser = TestParser::new(concat!("enum InvalidEnum {\n", "  ValueA\n", "};",));
        assert_eq!(parser.error(), "enum declaration must explicitly use an underlying type");
    }
}

#[test]
fn forward_class_declarations() {
    let parser = TestParser::new("struct ForwardDeclared;");
    assert_eq!(parser.error(), "Forward declaration of classes is not supported");
}

#[test]
fn unexpected_tokens() {
    let parser = TestParser::new("namespace A { @invalid_token; }");
    assert_eq!(parser.error(), "Unexpected token \"@\": Expecting declaration");
}

// --- Ours: the shape of the tree. ---

/// The nodes below `node` as `Type[children]`, with the text of the nodes without children.
fn shape(node: Node<'_>) -> String {
    let children: Vec<String> = node.children_range().map(shape).collect();
    if children.is_empty() {
        return format!("{:?}'{}'", node.type_(), node.str());
    }
    format!("{:?}[{}]", node.type_(), children.join(" "))
}

fn shapes(parser: &TestParser) -> Vec<String> {
    assert_eq!(parser.error(), "");
    parser.root().children_range().map(shape).collect()
}

#[test]
fn tree_of_a_variable() {
    let parser = TestParser::new("static const A::B &a = b, c[2] = {1, d.e};");
    assert_eq!(
        shapes(&parser),
        [concat!(
            "VarDecl[",
            "IdType[StaticStmt'static' Const'const' IdQualified[Id'A' NamespaceSeparator'::' Id'B']] ",
            "Declarator[Reference'&' IdQualified[Id'a'] AssignStmt[Expr[LocalVar[IdQualified[Id'b']]]]] ",
            "Declarator[IdQualified[Id'c'] ArrayDecl[Subscript[Expr[NumConst'2']]] AssignStmt[InitializerList[",
            "Initializer[Expr[NumConst'1']] ",
            "Initializer[Expr[LocalVar[IdQualified[Id'd']] Op'.' LocalVar[IdQualified[Id'e']]]]",
            "]]]",
            "]"
        )]
    );
}

#[test]
fn tree_of_a_function() {
    // The declaration that is tried first leaves nothing behind.
    let parser = TestParser::new("void f(T<int> x) { p->g(x); if (x) {} else {} }\nint h();");
    assert_eq!(
        shapes(&parser),
        [
            concat!(
                "FuncDecl[IdType[IdQualified[Id'void']] IdQualified[Id'f'] ",
                "FuncArgList[FuncArg[IdType[IdQualified[Id'T' TemplateParamList[Expr[LocalVar[IdQualified[Id'int']]]]]] ",
                "Declarator[IdQualified[Id'x']]]] ",
                "LocalScope[",
                "LocalStmt[Expr[LocalVar[IdQualified[Id'p']] OpDeref'->' ",
                "FuncCall[IdQualified[Id'g'] FuncParamList[Expr[LocalVar[IdQualified[Id'x']]]]]]] ",
                "IfStmt[Condition[LocalStmt[Expr[LocalVar[IdQualified[Id'x']]]]] LocalScope'{}'] ",
                "ElseStmt[LocalScope'{}']",
                "]]"
            ),
            "FuncForwardDecl[IdType[IdQualified[Id'int']] IdQualified[Id'h'] FuncArgList'()']",
        ]
    );
    // The neighbors are linked both ways, and the template tokens are angle brackets again.
    let [first, last] = [parser.root().child_first(), parser.root().child_last()];
    assert_eq!((first.next().id, last.prev().id), (last.id, first.id));
    assert_eq!(last.str(), "int h();");
    assert!(!parser.parser.token_types_str().contains(['Y', 'z']));
}

#[test]
fn tree_of_a_preprocessor_directive() {
    let parser = TestParser::new("#define A \\\n  1\nint a : 3 = 2;\nstruct S { int b : 3 = 2; };");
    // A bit field is only taken in a class: outside of it this is an error.
    assert_eq!(parser.root().child_first().type_(), NodeType::Preprocessor);
    assert_eq!(parser.root().child_first().str(), "#define A \\\n  1");
    assert_ne!(parser.error(), "");

    let parser = TestParser::new("struct S { int b : 3 = 2; };");
    assert_eq!(
        shapes(&parser),
        [concat!(
            "ClassDecl[IdQualified[Id'S'] LocalScope[VarDecl[IdType[IdQualified[Id'int']] ",
            "Declarator[IdQualified[Id'b'] BitField[Expr[NumConst'3']] AssignStmt[Expr[NumConst'2']]]]]]"
        )]
    );
}
