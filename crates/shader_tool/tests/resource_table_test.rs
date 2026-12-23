// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/resource_table_test.cc (v5.3.1).

//! Resource tables, entry points and pipelines.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod common;

use common::process_test_string;
use shader_tool::enums::Language;

#[test]
fn resource_guard() {
    {
        let input = r#"
void my_func() {
  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;
}
"#;
        let expect = r#"
void my_func() {

#if defined(CREATE_INFO_draw_resource_id_varying)
#line 3
  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;

#endif
#line 4
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
uint my_func() {
  uint i = 0;
  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;
  return i;
}
"#;
        let expect = r#"
uint my_func() {

#if defined(CREATE_INFO_draw_resource_id_varying)
#line 3
  uint i = 0;
  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;
  return i;

#else
#line 3
  return uint(0);
#endif

}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
uint my_func() {
  uint i = 0;
  {
    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;
  }
  return i;
}
"#;
        let expect = r#"
uint my_func() {
  uint i = 0;
  {

#if defined(CREATE_INFO_draw_resource_id_varying)
#line 5
    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;

#endif
#line 6
  }
  return i;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
uint my_func() {
  uint i = 0;
  {
    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;
    i += buffer_get(draw_resource_id, resource_id_buf)[0];
  }
  return i;
}
"#;
        let expect = r#"
uint my_func() {
  uint i = 0;
  {

#if defined(CREATE_INFO_draw_resource_id_varying)
#line 5

#if defined(CREATE_INFO_draw_resource_id)
#line 5
    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;
    i += buffer_get(draw_resource_id, resource_id_buf)[0];

#endif

#endif
#line 7
  }
  return i;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        // Guard in template.
        let input = r#"
template<> uint my_func<uint>(uint i) {
  return buffer_get(draw_resource_id, resource_id_buf)[i];
}
"#;
        let expect = r#"
           uint my_funcTuint(uint i) {

#if defined(CREATE_INFO_draw_resource_id)
#line 3
  return buffer_get(draw_resource_id, resource_id_buf)[i];

#else
#line 3
  return uint(0);
#endif
#line 4
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn srt_mutations() {
    {
        let input = r#"
float fn([[resource_table]] SRT &srt) {
  return srt.member;
}
"#;
        let expect = r#"

#if defined(CREATE_INFO_SRT)
#line 2
float fn(SRT  srt) {
  return srt_access(SRT, member);
}

#endif
#line 5
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
float fn([[resource_table]] SRT srt) {
  return srt.member;
}
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "Shader Resource Table arguments must be references.");
    }
    {
        let input = r#"
float fn([[resource_table]] SRT &srt) {
  [[resource_table]] OtherSRT &other_srt = srt.other_srt;
  return other_srt.member;
}
"#;
        let expect = r#"

#if defined(CREATE_INFO_SRT)
#line 2
float fn(SRT  srt) {

  return srt_access(OtherSRT, member);
}

#endif
#line 6
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn srt_method() {
    {
        let input = r#"
struct SRT {
  [[resource_table]] srt_t<T> a;

  void method(int t) {
    this->a;
  }
};
"#;
        let expect = r#"
#define access_SRT_a() T_ctor_()
#ifdef CREATE_INFO_RES_PASS_SRT
CREATE_INFO_RES_PASS_SRT
#endif
#ifdef CREATE_INFO_RES_BATCH_SRT
CREATE_INFO_RES_BATCH_SRT
#endif
#ifdef CREATE_INFO_RES_GEOMETRY_SRT
CREATE_INFO_RES_GEOMETRY_SRT
#endif
#ifdef CREATE_INFO_RES_SHARED_VARS_SRT
CREATE_INFO_RES_SHARED_VARS_SRT
#endif
#line 2
struct SRT {
                           T  a;
#line 16
};

#ifndef GPU_METAL
SRT SRT_ctor_();
void _method(SRT  this_, int t);
SRT SRT_new_();
#endif
#line 2
                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}



#if defined(CREATE_INFO_SRT)
#line 5
  void _method(SRT  this_, int t) {
    srt_access(SRT, a);
  }
#endif
       SRT SRT_new_()
{
  SRT result;
  result.a = T_new_();
  return result;
#line 7
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
}

#[test]
fn srt_compilation_constant() {
    {
        let input = r#"
struct A {
  [[compilation_constant]] uint a;
};
struct B {
  [[resource_table]] A srt;
  [[compilation_constant]] uint a;
};
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Redefinition of compilation constant 'a'");
    }
}

#[test]
fn srt_template_wrapper() {
    {
        let input = r#"
struct SRT {
  [[resource_table]] srt_t<T> a;
};
"#;
        let expect = r#"
#define access_SRT_a() T_ctor_()
#ifdef CREATE_INFO_RES_PASS_SRT
CREATE_INFO_RES_PASS_SRT
#endif
#ifdef CREATE_INFO_RES_BATCH_SRT
CREATE_INFO_RES_BATCH_SRT
#endif
#ifdef CREATE_INFO_RES_GEOMETRY_SRT
CREATE_INFO_RES_GEOMETRY_SRT
#endif
#ifdef CREATE_INFO_RES_SHARED_VARS_SRT
CREATE_INFO_RES_SHARED_VARS_SRT
#endif
#line 2
struct SRT {
                           T  a;
#line 12
};

#ifndef GPU_METAL
SRT SRT_ctor_();
SRT SRT_new_();
#endif
#line 2
                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}


       SRT SRT_new_()
{
  SRT result;
  result.a = T_new_();
  return result;
#line 3
}

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.source, expect);
        assert_eq!(result.error, "");
    }
    {
        let input = r#"
struct SRT {
  [[resource_table]] T a;
};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "Members declared with the [[resource_table]] attribute must wrap their type with the srt_t<T> template."
        );
    }
    {
        let input = r#"
struct SRT {
  srt_t<T> a;
};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(
            result.error,
            "The srt_t<T> template is only to be used with members declared with the [[resource_table]] attribute."
        );
    }
    {
        let input = r#"
struct SRT {
  [[resource_table]] srt_t<T> a[4];
};
"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        assert_eq!(result.error, "[[resource_table]] members cannot be arrays.");
    }
}

#[test]
fn entry_point_resources() {
    {
        let input = r#"
namespace ns {

struct VertOut {
  [[smooth]] float3 local_pos;
};

struct FragOut {
  [[frag_color(0)]] float3 color;
  [[frag_color(1), index(1)]] uint test;
};

template<typename T>
struct VertIn {
  [[attribute(0)]] T pos;
};
template struct VertIn<float>;


[[vertex]] void vertex_function([[resource_table]] Resources &srt,
                                [[in]] const VertIn<float> &v_in,
                                [[out, condition(cond)]] VertOut &v_out,
                                [[base_instance]] const int &base_instance,
                                [[point_size]] float &point_size,
                                [[clip_distance]] float (&clip_distance)[6],
                                [[layer]] int &layer,
                                [[viewport_index]] int &viewport_index,
                                [[position]] float4 &out_position)
{
  base_instance;
  point_size;
  clip_distance;
  layer;
  viewport_index;
  out_position;
}

[[fragment]] void fragment_function([[resource_table]] Resources &srt,
                                    [[in, condition(cond)]] const VertOut &v_out,
                                    [[out]] FragOut &frag_out,
                                    [[frag_depth(greater)]] float depth,
                                    [[frag_stencil_ref]] int stencil,
                                    [[layer]] const int &layer,
                                    [[viewport_index]] const int &viewport_index,
                                    [[point_coord]] const float2 pt_co,
                                    [[front_facing]] const bool facing,
                                    [[frag_coord]] const float4 in_position)
{
  layer;
  viewport_index;
  depth;
  stencil;
  in_position;
  pt_co;
  facing;
}

[[compute]] void compute_function([[resource_table]] Resources &srt,
                                  [[global_invocation_id]] const uint3 &global_invocation_id,
                                  [[local_invocation_id]] const uint3 &local_invocation_id,
                                  [[local_invocation_index]] const uint &local_invocation_index,
                                  [[work_group_id]] const uint3 &workgroup_id,
                                  [[num_work_groups]] const uint3 &num_work_groups)
{
  global_invocation_id;
  local_invocation_id;
  local_invocation_index;
  workgroup_id;
  num_work_groups;
}

}
"#;
        let expect = r#"


struct ns_VertOut {
             float3 local_pos;
};
#line 4
                          ns_VertOut ns_VertOut_ctor_() {ns_VertOut r;r.local_pos=float3(0);return r;}
#line 8
struct ns_FragOut {
                    float3 color;
                              uint test;
};
#line 8
                          ns_FragOut ns_FragOut_ctor_() {ns_FragOut r;r.color=float3(0);r.test=0u;return r;}
#line 14
struct ns_VertInTfloat {
                   float pos;
};
#line 14
                               ns_VertInTfloat ns_VertInTfloat_ctor_() {ns_VertInTfloat r;r.pos=0.0f;return r;}
#line 20

#if defined(CREATE_INFO_Resources)
#line 20

#if defined(ENTRY_POINT_ns_vertex_function)
#line 20
           void ns_vertex_function(
#line 28
                                                                 )
{
#if defined(GPU_VERTEX_SHADER)
#line 29
  Resources srt = Resources_ctor_();
  gpu_BaseInstance;
  gl_PointSize;
  gl_ClipDistance;
  gl_Layer;
  gpu_ViewportIndex;
  gl_Position;

#endif
#line 36
}
#endif
#endif
#line 38

#if defined(CREATE_INFO_Resources)
#line 38

#if defined(ENTRY_POINT_ns_fragment_function)
#line 38
             void ns_fragment_function(
#line 47
                                                                           )
{
#if defined(GPU_FRAGMENT_SHADER)
#line 48
  Resources srt = Resources_ctor_();
  gl_Layer;
  gpu_ViewportIndex;
  gl_FragDepth;
  gl_FragStencilRefARB;
  gl_FragCoord;
  gl_PointCoord;
  gl_FrontFacing;

#endif
#line 56
}
#endif
#endif
#line 58

#if defined(CREATE_INFO_Resources)
#line 58

#if defined(ENTRY_POINT_ns_compute_function)
#line 58
            void ns_compute_function(
#line 63
                                                                                  )
{
#if defined(GPU_COMPUTE_SHADER)
#line 64
  Resources srt = Resources_ctor_();
  gl_GlobalInvocationID;
  gl_LocalInvocationID;
  gl_LocalInvocationIndex;
  gl_WorkGroupID;
  gl_NumWorkGroups;

#endif
#line 70
}
#endif
#endif
"#;
        let expect_infos = r#"#pragma once



GPU_SHADER_CREATE_INFO(ns_VertInTfloat)
.vertex_in(0, Type::float_t, "pos")
GPU_SHADER_CREATE_END()


GPU_SHADER_CREATE_INFO(ns_FragOut)
FRAGMENT_OUT(0, float3, ns_FragOut_color)
FRAGMENT_OUT_DUAL(1, uint, ns_FragOut_test, SRC_1)
GPU_SHADER_CREATE_END()


GPU_SHADER_INTERFACE_INFO(ns_VertOut_t)
SMOOTH(float3, ns_VertOut_local_pos)
GPU_SHADER_INTERFACE_END()



GPU_SHADER_CREATE_INFO(ns_vertex_function_infos_)
.additional_info_with_condition("Resources")
ADDITIONAL_INFO(ns_VertInTfloat)
.vertex_out(ns_VertOut_t, [](blender::Span<CompilationConstant> constants) { int cond = ShaderCreateInfo::find_constant(constants, "cond"); return cond;})
BUILTINS(BuiltinBits::INSTANCE_ID)
BUILTINS(BuiltinBits::POINT_SIZE)
.builtins(BuiltinBits::LAYER)
.builtins(BuiltinBits::VIEWPORT_INDEX)
.builtins(BuiltinBits::CLIP_DISTANCES)
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(ns_fragment_function_infos_)
DEPTH_WRITE(DepthWrite::GREATER)
BUILTINS(BuiltinBits::STENCIL_REF)
BUILTINS(BuiltinBits::POINT_COORD)
BUILTINS(BuiltinBits::FRONT_FACING)
BUILTINS(BuiltinBits::FRAG_COORD)
.additional_info_with_condition("Resources")
.additional_info_with_condition("ns_FragOut")
.builtins(BuiltinBits::LAYER)
.builtins(BuiltinBits::VIEWPORT_INDEX)
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(ns_compute_function_infos_)
.additional_info_with_condition("Resources")
BUILTINS(BuiltinBits::GLOBAL_INVOCATION_ID)
BUILTINS(BuiltinBits::LOCAL_INVOCATION_ID)
BUILTINS(BuiltinBits::LOCAL_INVOCATION_INDEX)
BUILTINS(BuiltinBits::WORK_GROUP_ID)
BUILTINS(BuiltinBits::NUM_WORK_GROUP)
GPU_SHADER_CREATE_END()

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        let infos = result.metadata.serialize_infos();
        assert_eq!(result.source, expect);
        assert_eq!(infos, expect_infos);
        assert_eq!(result.error, "");
    }
}

#[test]
fn conditional_linting() {
    {
        let input = r#"
void foo([[condition(false)]] float a) {}
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Condition attribute is only allowed on resources declaration");
    }
    {
        let input = r#"
struct foo { [[condition(false)]] float a; };
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Condition attribute is only allowed on resources declaration");
    }
    {
        let input = r#"
struct foo { [[condition(false)]] [[shared]] float a; };
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "Condition attribute is not compatible with resource type 'SHARED'");
    }
    {
        let input = r#"
struct foo { [[condition(false)]] [[push_constant]] float a; };
"#;
        let result = process_test_string(input, Language::BSL);
        assert_eq!(result.error, "");
    }
}

#[test]
fn pipeline_description() {
    {
        let input = r#"
namespace ns {

PipelineGraphic graphic_pipe(vertex_func, fragment_func, Type{.a = true, .b = 9, .c = 3u});
PipelineCompute compute_pipe(compute_func, Type{.a = true, .b = 8, .c = 7u});

}
"#;
        let expect = r#"






"#;
        let expect_infos = r#"#pragma once







GPU_SHADER_CREATE_INFO(ns_graphic_pipe)
GRAPHIC_SOURCE("test.bsl")
VERTEX_FUNCTION("vertex_func")
FRAGMENT_FUNCTION("fragment_func")
ADDITIONAL_INFO(vertex_func_infos_)
ADDITIONAL_INFO(fragment_func_infos_)
COMPILATION_CONSTANT(bool, a, true)
COMPILATION_CONSTANT(int, b, 9)
COMPILATION_CONSTANT(uint, c, 3u)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(ns_compute_pipe)
COMPUTE_SOURCE("test.bsl")
COMPUTE_FUNCTION("compute_func")
ADDITIONAL_INFO(compute_func_infos_)
COMPILATION_CONSTANT(bool, a, true)
COMPILATION_CONSTANT(int, b, 8)
COMPILATION_CONSTANT(uint, c, 7u)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

"#;
        let result = process_test_string(input, Language::BLENDER_GLSL);
        let infos = result.metadata.serialize_infos();
        assert_eq!(result.source, expect);
        assert_eq!(infos, expect_infos);
        assert_eq!(result.error, "");
    }
}
