// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/templates_test.cc (v5.3.1).

//! Templates.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod common;

use common::{process_test_local, process_test_string};
use shader_tool::enums::Language;

#[test]
fn template() {
    {
        let input = r#"
template<typename T>
void func() { T::fn(); }
template void func<A>();
"#;
        let expect = r#"

void funcTA() { A_fn(); }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<typename T> void f(T a) {}
struct A {};
template void f<A>(A);
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<typename T>
void func() { T a; }
template void func<float>();
"#;
        let expect = r#"

void funcTfloat() {
#line 3
              float a;
#line 3
                   }

"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<int U>
int func() { return U; }
template void func<1 + 3>();
"#;
        let expect = r#"

int funcT4() {
#line 3
             return 4; }

"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        // CRTP.
        let input = r#"
template<typename T> struct A {
  void f(T t)
  {
    t.f();
  }
};

struct U {
  void f() {}
};

template struct A<U>;
"#;
        let expect = r#"#line 9
struct U {
  int _pad;
};
#line 9
U U_ctor_() {U r;r._pad=0;return r;}

#ifndef GPU_METAL
void _f(_ref(U ,this_));
#endif
#line 10
  void _f(_ref(U ,this_)) {
#line 10
            }
#line 2
                     struct ATU {
  int _pad;
#line 7
};
#line 2
ATU ATU_ctor_() {ATU r;r._pad=0;return r;}

#ifndef GPU_METAL
void _f(_ref(ATU ,this_), U _0);
#endif
#line 3
  void _f(_ref(ATU ,this_), U t)
  {
    _f(t);
  }
#line 15
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<typename T>
void func(T a) {a;}
template void func<float>(float a);
template<typename T>
void foo(T &a) {a;}
template void foo<float>(float &a);

void f(float a)
{
  func(a);
  foo(a);
}
"#;
        let expect = r#"

void func(float a) {a;}


void foo(_ref(float ,a)) {a;}


void f(float a)
{
  func(a);
  foo(a);
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    // Disabled until BSL 5.3 is default.
    if false {
        let input = r#"
template<typename T> void foo(T a) { a; }
template void foo<float>(float a);
template void foo<int>(int a);
template<> void foo<uint>(uint a) {}

void f(float a, int b, uint c)
{
  foo(a);
  foo(b);
  foo(c);
  foo<float>(a);
  foo<int>(b);
  foo<uint>(c);
}
"#;
        let expect = r#"
                     void fooTfloat(float a) {
#line 2
                                     a; }
#line 2
                     void fooTint(int a) {
#line 2
                                     a; }


           void fooTuint(uint a) { }

void f(float a, int b, uint c)
{
  fooTfloat(a);
  fooTint(b);
  fooTuint(c);
  fooTfloat(a);
  fooTint(b);
  fooTuint(c);
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<typename T, int i>
void func(T a) {
  a;
}
template void func<float, 1>(float a);
"#;
        let expect = r#"

void funcTfloatT1(float a) {
  a;
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
enum E : char { A, B };
template<int i, uint j, int k> int foo() { return int(i + j + k); }
template int foo<0xF + 2, 2, -1 - 2>();
template<enum E e, char i> E f() { return e; }
template E f<B, 2>();

int bar()
{
  foo<0xF + 2, 2, -1 - 2>();
  f<B, 1 + 1>();
}
"#;
        let expect = r#"

#define E char
#line 2
static constexpr char A = 0;
#line 2
static constexpr char B  = 1;
                               int fooT17T2T_3() {
#line 3
                                           return int(17 + 2 + -3);
#line 3
                                                                  }

                           E fT1T2() {
#line 5
                                   return 1; }


int bar()
{
  fooT17T2T_3();
  fT1T2();
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<int i, uint j, int k> E func() { return E(i + j + k); }
template E func<0x1, 2, -1>();
"#;
        let expect = r#"
E funcT0x1T2T_1() { return E(0x1 + 2 + -1); }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<enum E e, char i> E func() { return E(e + i); }
template E func<v, 2>();
"#;
        let expect = r#"
E funcTvT2() { return E(v + 2); }

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<> void func<T, Q>(T a) {a}
"#;
        let expect = r#"
           void funcTTTQ(T a) {a}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"template<typename T, int i = 0> void func(T a) {a;}"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Default arguments are not supported inside template declaration");
    }
    {
        let input = r#"template void func(float a);"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Template instantiation and specialization require explicit template arguments");
    }
    {
        let input = r#"template A<f> fn(A<f> a);"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Template instantiation and specialization require explicit template arguments");
    }
    {
        let input = r#"template<> A fn(A a) {}"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Template instantiation and specialization require explicit template arguments");
    }
    {
        let input = r#"template<> A<f> fn(A<f> a) {}"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Template instantiation and specialization require explicit template arguments");
    }
    {
        let input = r#"template<typename T, int i = 0> void func(T a) {a;}"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Default arguments are not supported inside template declaration");
    }
    {
        let input = r#"template void func(float a);"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Expected template arguments");
    }
    {
        let input = r#"template A<f> fn(A<f> a);"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Expected template arguments");
    }
    {
        let input = r#"template<> A fn(A a) {}"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Expected template arguments");
    }
    {
        let input = r#"template<> A<f> fn(A<f> a) {}"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Expected template arguments");
    }
    {
        let input = r#"func<float, 1>(a);"#;
        let expect = r#"funcTfloatT1(a);"#;
        let result = process_test_local(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"a.template func<float, 1>(a);"#;
        let expect = r#"_funcTfloatT1(a, a);"#;
        let result = process_test_local(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"this->template func<float, 1>(a);"#;
        let expect = r#"_funcTfloatT1(this_, a);"#;
        let result = process_test_local(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"A<B<1, 2>, C<1, D<T, -1>>> a;"#;
        let expect = r#"ATBT1T2TCT1TDTTT_1 a;"#;
        let result = process_test_local(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
struct T {};
template<int T, int U> struct B {};
template<int T, typename U> struct C {};
template<typename T, int U> struct D {};
template<typename T, typename U> struct A {};

template struct B<1, 2>;
template struct D<T, -1>;
template struct C<1, D<T, -1>>;
template struct A<B<1, 2>, C<1, D<T, -1>>>;

A<B<1, 2>, C<1, D<T, -1>>> a;
"#;
        let expect = r#"
struct T {int _pad;
#line 2
          };
#line 2
T T_ctor_() {T r;r._pad=0;return r;}
                       struct BT1T2 {int _pad;
#line 3
                                 };
#line 3
BT1T2 BT1T2_ctor_() {BT1T2 r;r._pad=0;return r;}

                            struct DTTT_1 {int _pad;
#line 5
                                      };
#line 5
DTTT_1 DTTT_1_ctor_() {DTTT_1 r;r._pad=0;return r;}
#line 4
                            struct CT1TDTTT_1 {int _pad;
#line 4
                                      };
#line 4
CT1TDTTT_1 CT1TDTTT_1_ctor_() {CT1TDTTT_1 r;r._pad=0;return r;}

                                 struct ATBT1T2TCT1TDTTT_1 {int _pad;
#line 6
                                           };
#line 6
ATBT1T2TCT1TDTTT_1 ATBT1T2TCT1TDTTT_1_ctor_() {ATBT1T2TCT1TDTTT_1 r;r._pad=0;return r;}
#line 13
ATBT1T2TCT1TDTTT_1 a;
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn template_struct() {
    {
        let input = r#"
template<typename T>
struct A {
  T a;
  A method(T b) const
  {
    return A<T>{b};
  }
};
template struct A<float>;
"#;
        let expect = r#"

struct ATfloat {
  float a;
#line 9
};


#ifndef GPU_METAL
ATfloat ATfloat_ctor_();
ATfloat _method(const ATfloat this_, float b);
#endif
#line 3
                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}

  ATfloat _method(const ATfloat this_, float b)
  {
    return _ctor(ATfloat) b _rotc() ;
  }


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<typename T>
struct A { T a; };
template struct A<float>;
"#;
        let expect = r#"

struct ATfloat {                                                              float a; };
#line 3
                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<> struct A<float>{
    float a;
};
"#;
        let expect = r#"
           struct ATfloat{
    float a;
};
#line 2
                                 ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
void func(A<float> a) {}
"#;
        let expect = r#"
void func(ATfloat a) {}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        // Struct templated methods.
        let input = r#"
namespace N {

template<typename B> struct A {
  B i;
  template<typename T> static void fn1(T a) {}
  template<typename T> static T fn2() { return T(0); }
  template<typename T> void fn3(T a) { i += int(fn4<T>()); }
  template<typename T> T fn4() { fn3(0); return T(0); }
};

template struct A<int>;

template void A<int>::fn1<int>(int);
template int A<int>::fn2<int>();
template void A<int>::fn3<int>(int);
template int A<int>::fn4<int>();

void fn(A<int> a)
{
  A<int>::fn1(0);
  A<int>::fn2<int>();
  a.fn3(0);
  a.fn4<int>();
}

}
"#;
        let expect = r#"


struct N_ATint {
  int i;
#line 10
};
#line 14
#ifndef GPU_METAL
N_ATint N_ATint_ctor_();
void N_ATint_fn1(int a);
int N_ATint_fn2Tint();
void _fn3(_ref(N_ATint ,this_), int a);
int _fn4Tint(_ref(N_ATint ,this_));
#endif
#line 4
                       N_ATint N_ATint_ctor_() {N_ATint r;r.i=0;return r;}

       void N_ATint_fn1(int a) {}
       int N_ATint_fn2Tint() { return int(0); }
void _fn3(_ref(N_ATint ,this_), int a) { this_.i += int(_fn4Tint(this_)); }
int _fn4Tint(_ref(N_ATint ,this_)) { _fn3(this_, 0); return int(0); }
#line 19
void N_fn(N_ATint a)
{
  N_ATint_fn1(0);
  N_ATint_fn2Tint();
  _fn3(a, 0);
  _fn4Tint(a);
}


"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<typename T> struct A {
  T a;
  A method(T b) const
  {
    A<T> a;
    A c;
    a.a = b;
    c.a = b;
    return a;
  }
};
template struct A<float>;
"#;
        let expect = r#"
                     struct ATfloat {
  float a;
#line 12
};
#line 2
ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}

#ifndef GPU_METAL
ATfloat _method(ATfloat this_, float _0);
#endif
#line 4
  ATfloat _method(ATfloat this_, float b)
  {
    ATfloat a;
    ATfloat c;
    a.a = b;
    c.a = b;
    return a;
  }
#line 15
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
template<int i> struct T {};

template<> struct T<0> {
  int b[1];
};

int f(T<0> a)
{
  return a.b[1];
}
"#;
        let expect = r#"#line 4
           struct TT0 {
  int b[1];
};
#line 4
TT0 TT0_ctor_() {TT0 r;for(int a =0;a < 1;++a) {r.b[a]=0;}return r;}
#line 8
int f(TT0 a)
{
  return a.b[1];
}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}
