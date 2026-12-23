#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes crates/nodes/src/shader/nodes/names_generated.rs: which GPU function a shader node's modes
call, and the numbers of the DNA enums the nodes' code reads, both taken from Blender's source.

Usage: shader_node_names.py <blender's source/blender folder>
"""

import ast
import os
import re
import sys

ENUM_FILES = [
    "makesdna/DNA_node_types.h",
    "makesdna/DNA_material_types.h",
    "makesdna/DNA_colorband_types.h",
    "makesdna/DNA_customdata_types.h",
    "makesdna/DNA_image_types.h",
]

# What the hand-written code reads, beside the names below.
CONSTANTS = """
SHD_AO_INSIDE SHD_ATTRIBUTE_GEOMETRY SHD_ATTRIBUTE_OBJECT SHD_ATTRIBUTE_INSTANCER
SHD_ATTRIBUTE_VIEW_LAYER SHD_ATTRIBUTE_LIGHT SHD_GLOSSY_MULTI_GGX SHD_PHYSICAL_CONDUCTOR
SHD_SUBSURFACE_RANDOM_WALK NODE_CLAMP_MINMAX COLBAND_BLEND_RGB COLBAND_BLEND_HSV COLBAND_BLEND_HSL
COLBAND_INTERP_LINEAR COLBAND_INTERP_EASE COLBAND_INTERP_B_SPLINE COLBAND_INTERP_CARDINAL
COLBAND_INTERP_CONSTANT SHD_SPACE_TANGENT SHD_SPACE_OBJECT SHD_SPACE_WORLD SHD_SPACE_BLENDER_OBJECT
SHD_SPACE_BLENDER_WORLD SHD_LIGHT_EVAL_GLOSSY CD_PROP_FLOAT3 CD_PROP_COLOR NODE_MAP_RANGE_SMOOTHSTEP
NODE_MAP_RANGE_SMOOTHERSTEP SHD_MATH_CLAMP SHD_MIXRGB_CLAMP SHD_NORMAL_MAP_CONVENTION_DIRECTX
SHD_NORMAL_MAP_BASE_DISPLACED SHD_TANGENT_UVMAP SHD_TANGENT_AXIS_X SHD_TANGENT_AXIS_Y
SHD_PROJ_EQUIRECTANGULAR SHD_INTERP_LINEAR SHD_INTERP_CLOSEST SHD_INTERP_CUBIC SHD_INTERP_SMART
IMA_ALPHA_IGNORE IMA_ALPHA_CHANNEL_PACKED IMA_ALPHA_PREMUL SHD_IMAGE_EXTENSION_EXTEND
SHD_IMAGE_EXTENSION_REPEAT SHD_IMAGE_EXTENSION_CLIP SHD_IMAGE_EXTENSION_MIRROR SHD_PROJ_FLAT
SHD_PROJ_BOX SHD_PROJ_SPHERE SHD_PROJ_TUBE SHD_SKY_PREETHAM SHD_SKY_HOSEK SHD_SKY_SINGLE_SCATTERING
NODE_VECTOR_MATH_DIVIDE NODE_VECTOR_MATH_SNAP SHD_VECT_TRANSFORM_SPACE_CAMERA
SHD_VECT_TRANSFORM_SPACE_WORLD SHD_VECT_TRANSFORM_SPACE_OBJECT SHD_VECT_TRANSFORM_SPACE_LIGHT
SHD_VECT_TRANSFORM_TYPE_NORMAL SHD_VECT_TRANSFORM_TYPE_VECTOR SHD_VECT_TRANSFORM_TYPE_POINT
NODE_MIX_MODE_NON_UNIFORM IMA_SRC_TILED
""".split()


def without_comments(text):
    return re.sub(r"//[^\n]*", "", re.sub(r"/\*.*?\*/", "", text, flags=re.S))


def evaluate(expression, known):
    """The value of an integer expression of C, by Python's own parser."""

    def walk(node):
        if isinstance(node, ast.Expression):
            return walk(node.body)
        if isinstance(node, ast.Constant) and isinstance(node.value, int):
            return node.value
        if isinstance(node, ast.Name):
            return known[node.id]
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -walk(node.operand)
        if isinstance(node, ast.BinOp):
            left, right = walk(node.left), walk(node.right)
            for kind, function in (
                (ast.LShift, lambda: left << right),
                (ast.BitOr, lambda: left | right),
                (ast.Add, lambda: left + right),
                (ast.Sub, lambda: left - right),
            ):
                if isinstance(node.op, kind):
                    return function()
        raise ValueError(expression)

    return walk(ast.parse(re.sub(r"\b(\d+)[uU]\b", r"\1", expression).strip(), mode="eval"))


def read_enums(source):
    known = {}
    for name in ENUM_FILES:
        path = os.path.join(source, name)
        if not os.path.exists(path):
            continue
        with open(path, encoding="utf8") as file:
            text = without_comments(file.read())
        for body in re.findall(r"\benum\b[^;{(]*\{([^}]*)\}", text):
            value = -1
            for item in body.split(","):
                match = re.match(r"\s*(\w+)\s*(?:=\s*(.+))?$", item.strip(), flags=re.S)
                if not match:
                    continue
                try:
                    value = evaluate(match[2], known) if match[2] else value + 1
                except (ValueError, KeyError, SyntaxError):
                    continue
                known[match[1]] = value
        for name, value in re.findall(r"#\s*define (\w+)\s+\(?(1 << \d+|\d+)\)?\s*$", text, flags=re.M):
            known.setdefault(name, evaluate(value, known))
    return known


def main():
    source = sys.argv[1]
    known = read_enums(source)
    out = [
        "// SPDX-FileCopyrightText: 2005 Blender Authors",
        "// SPDX-FileCopyrightText: 2026 RustBlender authors",
        "//",
        "// SPDX-License-Identifier: GPL-2.0-or-later",
        "//",
        "// Written by tools/shader_node_names.py from Blender v5.3.1: do not edit.",
        "",
        "//! The names of the GPU functions by a node's modes, and the numbers of DNA enums.",
        "",
    ]
    for name in CONSTANTS:
        out.append(f"pub const {name}: i32 = {known[name]};")

    def table(name, doc, cases):
        out.extend(["", f"/// {doc}", "#[must_use]", f"pub fn {name}(mode: i32) -> Option<&'static str> {{"])
        out.append("    Some(match mode {")
        for number, text in sorted(cases.items()):
            out.append(f'        {number} => "{text}",')
        out.extend(["        _ => return None,", "    })", "}"])

    def cases_of(text, numbers=known):
        return {numbers[c]: n for c, n in re.findall(r"case (\w+):\s*return \"(\w+)\"", text)}

    def functions(file, folder="nodes/shader/nodes"):
        with open(os.path.join(source, folder, file), encoding="utf8") as handle:
            text = without_comments(handle.read())
        return re.findall(r"^static const char \*gpu_shader_get_name\(.*?^\}", text, flags=re.S | re.M)

    for file, names in (
        ("node_shader_mapping.cc", ["mapping"]),
        ("node_shader_mix_rgb.cc", ["mix_rgb"]),
        ("node_shader_sepcomb_color.cc", ["separate_color", "combine_color"]),
        ("node_shader_vector_math.cc", ["vector_math"]),
        ("node_shader_vector_rotate.cc", ["vector_rotate"]),
    ):
        for name, function in zip(names, functions(file), strict=True):
            table(name, f"`gpu_shader_get_name` of {file}.", cases_of(function))
    for name in ("boolean_math", "integer_math"):
        (function,) = functions(f"node_fn_{name}.cc", "nodes/function/nodes")
        table(name, f"`gpu_shader_get_name` of node_fn_{name}.cc.", cases_of(function))
    (map_range,) = functions("node_shader_map_range.cc")
    vector, scalar = map_range.split("else")
    table("map_range_vector", "Of node_shader_map_range.cc, for vectors.", cases_of(vector))
    table("map_range", "Of node_shader_map_range.cc, for numbers.", cases_of(scalar))
    (mix,) = functions("node_shader_mix.cc")
    ramp = {known[c]: n for c, n in re.findall(r"case (MA_RAMP_\w+):\s*return \"(\w+)\"", mix)}
    table("mix_color", "Of node_shader_mix.cc, for colors.", ramp)
    for file, name in (("node_shader_tex_noise.cc", "tex_noise"), ("node_shader_tex_voronoi.cc", "tex_voronoi")):
        (function,) = functions(file)
        cases = {}
        for case, body in re.findall(r"case (\w+):\s*return std::array\{(.*?)\}", function, flags=re.S):
            for dimensions, text in enumerate(re.findall(r'"(\w+)"', body), 1):
                cases[known[case] * 8 + dimensions] = text
        table(name, f"Of {file}, by eight times the type and the dimensions.", cases)
    with open(os.path.join(source, "nodes/intern/math_functions.cc"), encoding="utf8") as handle:
        text = without_comments(handle.read())
    start = text.index("get_float_math_operation_info(const int")
    text = text[start : text.index("\n}", start)]
    math = {
        known[case]: name
        for case, name in re.findall(r"case (\w+):\s*RETURN_OPERATION_INFO\(\s*\"[^\"]*\",\s*\"(\w+)\"", text)
    }
    table("math", "`FloatMathOperationInfo::shader_name`.", math)
    path = os.path.join(os.path.dirname(__file__), "../crates/nodes/src/shader/nodes/names_generated.rs")
    with open(path, "w", encoding="utf8", newline="\n") as handle:
        handle.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
