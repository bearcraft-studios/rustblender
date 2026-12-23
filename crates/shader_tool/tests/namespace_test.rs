// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/namespace_test.cc (v5.3.1).

//! Namespaces and `using`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod common;

use common::process_test_string;
use shader_tool::enums::Language;

#[test]
fn namespace() {
    {
        let input = r#"
struct C {};
void fn(C b) {}
namespace B {
struct D {};
void fn(D b) {}
void fn2()
{
  fn(C{});
}
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Call to function is ambiguous. Specify namespace to remove ambiguity.");
    }
    {
        let input = r#"
namespace A {
int func(int a) { return 0; }
int func2(int a)
{
  int func = func();
  return func;
}
}
"#;
        let expect = r#"

int A_func(int a) { return 0; }
int A_func2(int a)
{
  int func = A_func();
  return func;
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
namespace A {
struct S {};
int func(int a)
{
  S s;
  return B::func(int a);
}
int func2(int a)
{
  T s;
  s.S;
  s.func;
  return func(int a);
}
}
"#;
        let expect = r#"

struct A_S {                                                 int _pad;};
#line 3
                   A_S A_S_ctor_() {A_S r;r._pad=0;return r;}
int A_func(int a)
{
  A_S s;
  return B_func(int a);
}
int A_func2(int a)
{
  T s;
  s.S;
  s.func;
  return A_func(int a);
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
namespace A::B {
int func(int a)
{
  return a;
}
int func2(int a)
{
  return func(int a);
}
}
"#;
        let expect = r#"

int A_B_func(int a)
{
  return a;
}
int A_B_func2(int a)
{
  return A_B_func(int a);
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
namespace A {
void a() {}
namespace B {
void b() { a(); }
}
void f() { B::b(); }
}
"#;
        let expect = r#"

void A_a() {}

void A_B_b() { A_a(); }

void A_f() { A_B_b(); }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
namespace A {
int test(int a) {}
int func(int a)
{
  using B::test;
  return test(a);
}
}
"#;
        let expect = r#"

int A_test(int a) {}
int A_func(int a)
{

  return B_test(a);
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int func(int a)
{
  using B = A::S;
  B b;
  using C = A::F;
  C f = A::B();
  f = B();
  B d;
}
"#;
        let expect = r#"
int func(int a)
{

  A_S b;

  A_F f = A_B();
  f = B();
  A_S d;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
namespace A::B {
void func() {}
struct S {};
}
namespace A::B {
using A::B::func;
using S = A::B::S;
void test() {
  S s;
  func();
}
}
"#;
        let expect = r#"

void A_B_func() {}
struct A_B_S {                                                       int _pad;};
#line 4
                     A_B_S A_B_S_ctor_() {A_B_S r;r._pad=0;return r;}
#line 9
void A_B_test() {
  A_B_S s;
  A_B_func();
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
using B = A::T;
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "The `using` keyword is not allowed in global scope.");
    }
    {
        let input = r#"
namespace A {
using namespace B;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "Unsupported `using namespace`. Add individual `using` directives for each needed symbol."
        );
    }
    {
        let input = r#"
namespace A {
using B::func;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "The `using` keyword is only allowed in namespace scope to make visible symbols from the same namespace declared in another scope, potentially from another file."
        );
    }
    {
        let input = r#"
namespace A {
using C = B::func;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "The `using` keyword is only allowed in namespace scope to make visible symbols from the same namespace declared in another scope, potentially from another file."
        );
    }
    {
        // Template on the same line as function signature inside a namespace.
        // Template instantiation with other functions.
        let input = r#"
namespace NS {
template<typename T> T read(T a)
{
  return a;
}
template float read<float>(float);
float write(float a){ return a; }
}
"#;
        let expect = r#"

float NS_read(float a)
{
  return a;
}

float NS_write(float a){ return a; }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        // Struct with member function inside namespace.
        let input = r#"
namespace NS {
struct S {
  static S static_method(S s) {
    return S(0);
  }
  S other_method(int s) {
    this->some_method();
    return S(0);
  }
};
} // End of namespace
"#;
        let expect = r#"

struct NS_S {
#line 11
int _pad;};


#ifndef GPU_METAL
NS_S NS_S_ctor_();
NS_S NS_S_static_method(NS_S s);
NS_S _other_method(_ref(NS_S ,this_), int s);
#endif
#line 3
                    NS_S NS_S_ctor_() {NS_S r;r._pad=0;return r;}
         NS_S NS_S_static_method(NS_S s) {
    return NS_S(0);
  }
  NS_S _other_method(_ref(NS_S ,this_), int s) {
    _some_method(this_);
    return NS_S(0);
  }


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        // Template specialization inside namespace.
        let input = r#"
namespace NS {
template<> Type a<Type>() {}
}
"#;
        let expect = r#"

           Type NS_aTType() {}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        // Half namespace specified identifiers and methods.
        let input = r#"
namespace NS {
struct B {
  int i;
  static int D() { return B::C().R(); }
  static int E() { return C().R(); }
  static B C() { return B(0); }
  int R() { return R(); }
};
B fn() { return B::C(); }
}
"#;
        let expect = r#"

struct NS_B {
  int i;
#line 9
};

#ifndef GPU_METAL
NS_B NS_B_ctor_();
int NS_B_D();
int NS_B_E();
NS_B NS_B_C();
int _R(_ref(NS_B ,this_));
#endif
#line 3
                    NS_B NS_B_ctor_() {NS_B r;r.i=0;return r;}

         int NS_B_D() { return _R(NS_B_C()); }
         int NS_B_E() { return _R(NS_B_C()); }
         NS_B NS_B_C() { return NS_B(0); }
  int _R(_ref(NS_B ,this_)) { return _R(this_); }

NS_B NS_fn() { return NS_B_C(); }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn using() {
    {
        let input = r#"
struct T {};

namespace A { struct T {}; }

namespace B {

void b(T f) {}

using T = A::T;

void c(T f) {}
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "");
    }
}
