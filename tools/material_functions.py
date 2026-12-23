# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""The table of node functions, read from the original's shader sources.

    python tools/material_functions.py ../blender-src crates/gpu/src/material/gpu_material_library_generated.rs

Every function marked `[[node]]` in a `.bsl.hh` file gets a row: its name, its file and its parameters as
`parse_library_functions_ast` (gpu/shader_tool/processor.cc) reads them: a reference that is not const is
an output, everything else an input, and KernelGlobals and ShadingData are always inputs. Never edit the
written file by hand; `gpu_material_library` has a test of its order.
"""
import pathlib
import re
import sys

TYPES = {
    "float": "Float", "float2": "Vec2", "float3": "Vec3", "float4": "Vec4", "float3x3": "Mat3",
    "float4x4": "Mat4", "int": "Int", "int2": "Int2", "int3": "Int3", "int4": "Int4", "bool": "Bool",
    "sampler1DArray": "Tex1DArray", "sampler2DArray": "Tex2DArray", "sampler2D": "Tex2D",
    "sampler3D": "Tex3D", "Closure": "Closure", "KernelGlobals": "KernelGlobals",
    "ShadingData": "ShadingData",
}
NODE = re.compile(r"\[\[node\]\]\s*void\s+(\w+)\s*\(([^)]*)\)", re.S)
ARG = re.compile(r"^(const\s+)?(\w+)\s*(&)?\s*(\w*)$")
ATTRIBUTE = re.compile(r"\[\[\w+\]\]")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main():
    source, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    rows, skipped = {}, []
    for path in sorted((source / "source" / "blender").rglob("*.bsl.hh")):
        for name, args in NODE.findall(strip_comments(path.read_text(encoding="utf-8"))):
            params = []
            for arg in (" ".join(ATTRIBUTE.sub("", a).split()) for a in args.split(",")):
                m = ARG.match(arg)
                if not m or m.group(2) not in TYPES:
                    params = None
                    skipped.append(f"{path.name}: {name}({arg})")
                    break
                kind = TYPES[m.group(2)]
                is_out = bool(m.group(3)) and not m.group(1) and kind not in ("KernelGlobals", "ShadingData")
                params.append((kind, "Out" if is_out else "In"))
            if params is None:
                continue
            if name in rows and rows[name] != (path.name, params):
                # `GPUFunctionDictionary::add` (Map) leaves the entry that is there, and `add_function` frees the
                # new one (gpu_shader_dependency.cc:319).
                skipped.append(f"{path.name}: {name} is declared twice, the first is kept")
                continue
            rows[name] = (path.name, params)
    lines = [
        "// SPDX-FileCopyrightText: 2026 RustBlender authors",
        "//",
        "// SPDX-License-Identifier: GPL-3.0-or-later",
        "",
        "//! Written by `tools/material_functions.py` from the original's `[[node]]` functions (v5.3.1). Not",
        "//! edited by hand.",
        "",
        "use super::gpu_material_library::GPUFunctionQual::{In, Out};",
        "use super::gpu_material_library::{GPUFunctionQual, GPUType, GPUType::*};",
        "",
        "/// A function's name, its source file and its parameters.",
        "pub(super) type Row = (&'static str, &'static str, &'static [(GPUType, GPUFunctionQual)]);",
        "",
        "/// Sorted by name.",
        "#[rustfmt::skip]",
        "pub(super) static FUNCTIONS: &[Row] = &[",
    ]
    for name in sorted(rows):
        file, params = rows[name]
        inner = ", ".join(f"({k}, {q})" for k, q in params)
        lines.append(f'    ("{name}", "{file}", &[{inner}]),')
    lines.append("];")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(rows)} node functions, {len(skipped)} skipped")
    for s in skipped:
        print("  skipped", s)


main()
