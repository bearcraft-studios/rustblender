// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/syntax_test.cc (v5.3.1).

//! The smaller lowering steps.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod common;

use common::{process_test_local, process_test_string};
use shader_tool::enums::Language;

#[test]
fn array() {
    {
        let input = r#"
float a[] = {0, 1};
float b[2] = {
    a[0],
    a(0, 1),
};
float d[] = {a[0], a(0, 1)};
"#;
        let expect = r#"
float a[2] = ARRAY_T(float) ARRAY_V( 0, 1 );
float b[2] = ARRAY_T(float) ARRAY_V(
    a[0],
    a(0, 1)
 );
float d[2] = ARRAY_T(float) ARRAY_V( a[0], a(0, 1) );
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(expect, result.source);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
float c[] = {};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Array size must be greater than zero.");
    }
    {
        let input = r#"
float c[0] = {};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Array size must be greater than zero.");
    }
    {
        let input = r#"
float2 c[2] = {{0, 1}, {0, 1}};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Nested initializer list is not supported.");
    }
    {
        let input = r#"
float a[] = {0, 1};
float b[2] = {a[0], a[1],};
float d[] = {a[0], a[1] + a[1]};
"#;
        let expect = r#"
float a[2] = {0, 1};
float b[2] = {a[0], a[1] };
float d[2] = {a[0], a[1] + a[1]};
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(expect, result.source);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"float c[];"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Definition of variable with array type needs an explicit size or an initializer");
    }
    {
        let input = r#"float c[] = {};"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Array size must be greater than zero");
    }
    {
        let input = r#"float c[][] = {};"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Multi-dimensional arrays cannot have implicit size");
    }
    {
        let input = r#"float c[0] = {};"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Array size must be greater than zero");
    }
    {
        let input = r#"float c[1][0] = {};"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Array size must be greater than zero");
    }
    {
        let input = r#"float2 c[2] = {{0, 1}, {0, 1}};"#;
        let expect = r#"float2 c[2] = {float2(0, 1), float2(0, 1)};"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(expect, result.source);
        assert_eq!(result.error, "");
    }
}

#[test]
fn swizzle() {
    {
        let input = r#"a.xyzw().aaa().xxx().grba().yzww; aaaa();"#;
        let expect = r#"a.xyzw  .aaa  .xxx  .grba  .yzww; aaaa();"#;
        let result = process_test_local(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn binary_literals() {
    {
        let input = r#"0b1 0b10u 0b10001000100010001000100010001000"#;
        let expect = r#"1 2u 2290649224"#;
        let result = process_test_local(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
#[ignore = "the original skips it but on macOS: this processing is only done for metal compatibility"]
fn matrix_constructors() {
    {
        let input = r#"mat3(a); mat3 a; my_mat4x4(a); mat2x2(a); mat3x2(a);"#;
        let expect = r#"__mat3x3(a); mat3 a; my_mat4x4(a); __mat2x2(a); mat3x2(a);"#;
        let result = process_test_string(input, Language::GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn comma_declaration() {
    {
        let input = r#"
struct A {
  int a, b;
};
"#;
        let expect = r#"
struct A {
  int a;int b;
};
#line 2
                 A A_ctor_() {A r;r.a=0;r.b=0;return r;}


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(expect, result.source);
        assert_eq!(result.error, "");
    }
}

#[test]
fn reference() {
    {
        let input = r#"void func() { auto &a = b; a.a = 0; c = a(a); a_c_a = a; }"#;
        let expect = r#"void func() {              b.a = 0; c = a(b); a_c_a = b; }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"void func() { const int &a = b; a.a = 0; c = a(a); }"#;
        let expect = r#"void func() {                   b.a = 0; c = a(b); }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"void func() { const int i = 0; auto &a = b[i]; a.a = 0; }"#;
        let expect = r#"void func() { const int i = 0;                 b[i].a = 0; }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"void func() { auto &a = b(0); }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Reference definitions cannot contain function calls.");
    }
    {
        let input = r#"void func() { int i = 0; auto &a = b[i++]; }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Reference definitions cannot have side effects.");
    }
    {
        let input = r#"void func() { auto &a = b[0 + 1]; }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "Array subscript inside reference declaration must be a single variable or a constant, not an expression."
        );
    }
    {
        let input = r#"void func() { auto &a = b[c]; }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "Cannot locate array subscript variable declaration. If it is a global variable, assign it to a temporary const variable for indexing inside the reference."
        );
    }
    {
        let input = r#"void func() { int c = 0; auto &a = b[c]; }"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Array subscript variable must be declared as const qualified.");
    }
    {
        let input = r#"auto &a = b;"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Unexpected token \"&\": Expecting declaration");
    }
    {
        let input = r#"
int b[1]; const int i = 0; auto &a = b[i]; a = 0;"#;
        let expect = r#"
int b[1]; const int i = 0;                 b[i]= 0;"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int b(int){ return 0; }
void f(){ auto &a = b(0); }
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Function calls are not allowed in reference definition");
    }
    {
        let input = r#"
int b(int){ return 0; }
void f(){ int c[1]; auto &a = c[b(0)]; }
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Function calls are not allowed in reference definition");
    }
    {
        let input = r#"
int b[1]; int i = 0; auto &a = b[i + 1];"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "Reference cannot bind to expression of non-const subscript index");
    }
    {
        let input = r#"
int b[1]; const int i = 0; auto &a = b[i + 1];"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int b; float &a = b;"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "Reference to type 'float' cannot bind to a value of unrelated type 'int'");
    }
    {
        let input = r#"
int b; int &a = b + 1;"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "Reference cannot bind to a temporary");
    }
    {
        // Only allowed in C++ if ref is const.
        let input = r#"
const int &a = 1;"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int b; int &a = b++;"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "Reference cannot bind to an expression with side effects");
    }
    {
        let input = r#"
int b; int &a = ++b;"#;
        let result = process_test_local(input, Language::BSL);
        assert_eq!(result.error, "Reference cannot bind to an expression with side effects");
    }
}

#[test]
fn constexpr() {
    {
        let input = r#"
static constexpr int a{1};
static constexpr int b = {3};
static constexpr int c = int(3);
static constexpr int d = 4;
static constexpr int e = {{4}};
static constexpr int f = (a + b / 2) * d - e;
static constexpr int g = floatBitsToInt(24);
static constexpr float h = intBitsToFloat(floatBitsToInt(24));
int func() { return f; }"#;
        let expect = r#"
static constexpr int a= 1;
static constexpr int b = 3;
static constexpr int c = 3;
static constexpr int d = 4;
static constexpr int e = 4;
static constexpr int f = 4;
static constexpr int g = 1103101952;
static constexpr float h = 24.0f;
int func() { return 4; }"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn constexpr_vector() {
    {
        let input = r#"
static constexpr float3 i = float3(0, 1.5f, 2u);
static constexpr int3 j = int3(i + int3(0, 1, 2)) + 1;
static constexpr float3 k = i + int3(0, 1, 2);
"#;
        let expect = r#"
static constexpr float3 i = float3(0.0f, 1.5f, 2.0f);
static constexpr int3 j = int3(1, 3, 5);
static constexpr float3 k = float3(0.0f, 2.5f, 4.0f);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
static constexpr int3 j = int3(0, 1, 2) + int2(1);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Invalid operands to binary expression ('int3' + 'int2')");
    }
    {
        let input = r#"
static constexpr int3 j = int3(int2(0), 2);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Constexpr variable 'j' must be initialized by a constant expression");
    }
    {
        let input = r#"
static constexpr int3 j = int3(0, 1, 2) + false;
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Invalid operands to binary expression ('int3' + 'bool')");
    }
    {
        let input = r#"
static constexpr int3 j = int2(0);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(
            result.error,
            "Constexpr variable 'j' must be initialized by a constant expression of type 'int3' but got 'int2'"
        );
    }
    {
        let input = r#"
static constexpr float3 a = float3(2.5f);
static constexpr int4 b = int4(-1);
"#;
        let expect = r#"
static constexpr float3 a = float3(2.5f, 2.5f, 2.5f);
static constexpr int4 b = int4(-1, -1, -1, -1);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
static constexpr float3 v = float3(1.0f, 2.0f, 3.0f);
static constexpr float3 mul_right = v * 2.0f;
static constexpr float3 mul_left = 2.0f * v;
static constexpr float3 sub_scalar = 10.0f - v;
static constexpr float3 div_scalar = v / 2.0f;
"#;
        let expect = r#"
static constexpr float3 v = float3(1.0f, 2.0f, 3.0f);
static constexpr float3 mul_right = float3(2.0f, 4.0f, 6.0f);
static constexpr float3 mul_left = float3(2.0f, 4.0f, 6.0f);
static constexpr float3 sub_scalar = float3(9.0f, 8.0f, 7.0f);
static constexpr float3 div_scalar = float3(0.5f, 1.0f, 1.5f);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
static constexpr int3 a = int3(1, -2, 3);
static constexpr int3 neg = -a;
static constexpr int3 bit_and = int3(7, 3, 1) & int3(3, 2, 1);
static constexpr int3 bit_or = int3(4, 2, 0) | int3(1, 1, 0);
static constexpr int3 shift = int3(1, 2, 4) << int3(1, 2, 0);
"#;
        let expect = r#"
static constexpr int3 a = int3(1, -2, 3);
static constexpr int3 neg = int3(-1, 2, -3);
static constexpr int3 bit_and = int3(3, 2, 1);
static constexpr int3 bit_or = int3(5, 3, 0);
static constexpr int3 shift = int3(2, 8, 4);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
static constexpr float3 v1 = float3(1.0f, 2.0f, 3.0f);
static constexpr float3 v2 = float3(2.0f, 2.0f, 1.0f);
static constexpr bool3 eq = equal(v1, v2);
static constexpr bool3 lt = lessThan(v1, v2);
static constexpr bool3 gte = greaterThanEqual(v1, v2);
"#;
        let expect = r#"
static constexpr float3 v1 = float3(1.0f, 2.0f, 3.0f);
static constexpr float3 v2 = float3(2.0f, 2.0f, 1.0f);
static constexpr bool3 eq = bool3(false, true, false);
static constexpr bool3 lt = bool3(true, false, false);
static constexpr bool3 gte = bool3(false, true, true);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    // NOT PORTED: two blocks the original leaves out itself ("Would be nice to support at some points").
    {
        let input = r#"
static constexpr int3 v = int3(1, 2, 3) / int3(1, 0, 1);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Division by zero during constexpr evaluation");
    }
    {
        let input = r#"
static constexpr int3 j = float3(1.0f, 2.0f, 3.0f);
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(
            result.error,
            "Constexpr variable 'j' must be initialized by a constant expression of type 'int3' but got 'float3'"
        );
    }
}

#[test]
fn auto() {
    {
        let input = r#"auto a{0};
auto b{0.0f};
auto c{0.0f + 0};
auto d = 0;
auto e = 0.0f;
auto f = 0.0f + 0;
auto g = a * b;
auto h = a * a;
float4x4 i[4];
auto j = i[0];
auto k = i[0][0];
auto l = i[0][0][0];
"#;
        let expect = r#"int a=int(0);
float b=float(0.0f);
float c=float(0.0f + 0);
int d = 0;
float e = 0.0f;
float f = 0.0f + 0;
float g = a * b;
int h = a * a;
float4x4 i[4];
float4x4 j = i[0];
float4 k = i[0][0];
float l = i[0][0][0];
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn array_aggregate() {
    {
        let input = r#"int a[4] = {0, 1, 2, 3};
"#;
        let expect = r#"int a[4] = {0, 1, 2, 3};
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"int a[4][2] = {{0,0}, {1,1}, {int{2},{2}}, {3,3}};
"#;
        let expect = r#"int a[4][2] = {{0,0}, {1,1}, {int(2),int(2)}, {3,3}};
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn attribute_capacity() {
    {
        let input = r#"[[capacity(my_const)]] int a[4];
"#;
        let expect = r#"                       int a[SRT_CONSTANT_my_const];
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"struct A { [[capacity(my_const)]] int a[4]; };
"#;
        let expect = r#"struct A {                        int a[SRT_CONSTANT_my_const];
#line 1
                                            };
#line 1
A A_ctor_() {A r;for(int a =0;a < SRT_CONSTANT_my_const;++a) {r.a[a]=0;}return r;}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}
