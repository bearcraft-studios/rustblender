// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/function_test.cc (v5.3.1).

//! Default arguments and entry points.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod common;

use common::process_test_string;
use shader_tool::enums::Language;

#[test]
fn struct_methods() {
    {
        let input = r#"
class S {
 private:
  int member;
  int this_member;

 public:
  static S construct()
  {
    S a;
    a.member = 0;
    a.this_member = 0;
    return a;
  }

  int another_member;

  S function(int i)
  {
    this->member = i;
    this_member++;
    return *this;
  }

  int size() const
  {
    return this->member;
  }
};

void main()
{
  S s = S::construct();
  f.f();
  f(0).f();
  f().f();
  l.o.t();
  l.o(0).t();
  l.o().t();
  l[0].o();
  l.o[0].t();
  l.o().t[0];
}
"#;
        let expect = r#"
struct S {

  int member;
  int this_member;
#line 16
  int another_member;
#line 29
};


#ifndef GPU_METAL
S S_ctor_();
S S_construct();
S _function(_ref(S ,this_), int i);
int _size(const S this_);
#endif
#line 2
                 S S_ctor_() {S r;r.member=0;r.this_member=0;r.another_member=0;return r;}
#line 8
         S S_construct()
  {
    S a;
    a.member = 0;
    a.this_member = 0;
    return a;
  }
#line 18
  S _function(_ref(S ,this_), int i)
  {
    this_.member = i;
    this_.this_member++;
    return this_;
  }

  int _size(const S this_)
  {
    return this_.member;
  }


void main()
{
  S s = S_construct();
  _f(f);
  _f(f(0));
  _f(f());
  _t(l.o);
  _t(_o(l, 0));
  _t(_o(l));
  _o(l[0]);
  _t(l.o[0]);
  _o(l).t[0];
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
struct A {
  int a;
  uint b;
  float fn1() { return a; }
  float fn2() { int fn2; return fn1(); }
  static float fn3() { int a; return a; }
};
"#;
        let expect = r#"
struct A {
  int a;
  uint b;
#line 8
};

#ifndef GPU_METAL
A A_ctor_();
float _fn1(_ref(A ,this_));
float _fn2(_ref(A ,this_));
float A_fn3();
#endif
#line 2
                 A A_ctor_() {A r;r.a=0;r.b=0u;return r;}


  float _fn1(_ref(A ,this_)) { return this_.a; }
  float _fn2(_ref(A ,this_)) { int fn2; return _fn1(this_); }
         float A_fn3() { int a; return a; }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
struct A {
  int a;
  float fn1(int a) { return a; }
};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Class member shadowing.");
    }
    {
        let input = r#"
struct A {
  int a;
  float fn1() { int a; return a; }
};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Class member shadowing.");
    }
    {
        let input = r#"
class S {
  int xzwy() const
  {
  }
};
"#;
        let _expect = r#"
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Method name matching swizzles accessor are forbidden.");
    }
}

#[test]
fn default_arguments() {
    {
        let input = r#"
int func(int a, int b = 0)
{
  return a + b;
}
"#;
        let expect = r#"
int func(int a, int b    )
{
  return a + b;
}
#line 2
int func(int a)
{
#line 2
  return func(a, 0);
}


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int func(int a = 0, const int b = 0)
{
  return a + b;
}
"#;
        let expect = r#"
int func(int a    , const int b    )
{
  return a + b;
}
#line 2
int func(int a)
{
#line 2
  return func(a, 0);
}
#line 2
int func()
{
#line 2
  return func(0);
}


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int2 func(int2 a = int2(0, 0)) {
  return a;
}
"#;
        let expect = r#"
int2 func(int2 a             ) {
  return a;
}
#line 2
int2 func()
{
#line 2
  return func(int2(0, 0));
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
void func(int a = 0) {
  a;
}
"#;
        let expect = r#"
void func(int a    ) {
  a;
}
#line 2
void func()
{
#line 2
  func(0);
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int func(int a, int b = 0)
{
  return a + b;
}

void f()
{
  func(1);
  func(1, 1);
}
"#;
        let expect = r#"
int func(int a, int b    )
{
  return a + b;
}

void f()
{
  func(1, 0);
  func(1, 1);
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
int func(int a = 0, const int b = 2)
{
  return a + b;
}

void f()
{
  func();
  func(1);
  func(1, 1);
}
"#;
        let expect = r#"
int func(int a    , const int b    )
{
  return a + b;
}

void f()
{
  func(0, 2);
  func(1, 2);
  func(1, 1);
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn function_overloads() {
    // Disabled until BSL 5.3 is default.
    if false {
        let input = r#"struct A {};
void f() {}
void f(int a) {}
void f(int a, float b) {}
void f(float2 a, float b) {}
void f(float a) {}
void func()
{
  int a;
  float b;
  float2 c;
  A d;
  f();
  f(a);
  f(a, b);
  f(c, b);
  f(c + 1 * 0.5f, b);
}
"#;
        let expect = r#"struct A {int _pad;
#line 1
          };
#line 1
A A_ctor_() {A r;r._pad=0;return r;}
void f() {
#line 2
          }
void f3(int a) {
#line 3
               }
void f4(int a, float b) {
#line 4
                        }
void f5(float2 a, float b) {
#line 5
                           }
void f6(float a) {
#line 6
                 }
void func()
{
  int a;
  float b;
  float2 c;
  A d;
  f();
  f3(a);
  f4(a, b);
  f5(c, b);
  f5(c + 1 * 0.5f, b);
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}
