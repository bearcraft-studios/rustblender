# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes what the original's RNA says of itself, for `tests/definitions.rs` to compare with ours.

    blender.exe -b --factory-startup --python dump_rna.py -- OUT.txt.zst

A line per struct, property, function and parameter: its path, then key=value, all separated by
tabs. Floats are their bits. Properties and classes Python registered are left out.
"""

import struct
import sys

import bpy
import zstandard

FLAGS = ["is_readonly", "is_animatable", "is_overridable", "is_required", "is_argument_optional", "is_never_none",
         "is_hidden", "is_skip_save", "is_skip_preset", "is_output", "is_registered", "is_registered_optional",
         "is_enum_flag", "is_library_editable", "is_path_output", "is_path_supports_blend_relative",
         "is_path_supports_templates", "is_deprecated"]


def esc(s):
    return str(s).replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n").replace("\x1f", "\\x")


def bits(x):
    return struct.pack(">f", x).hex()


def ident(x):
    return x.identifier if x else ""


def items(it):
    return "\x1f".join("|".join(esc(v) for v in (i.identifier, i.name, i.description, i.icon, i.value)) for i in it)


def prop(p, path):
    d = {"type": p.type, "subtype": p.subtype, "unit": p.unit, "name": p.name, "description": p.description,
         "context": p.translation_context, "icon": p.icon, "srna": ident(p.srna),
         "flags": ",".join(f[3:] for f in FLAGS if getattr(p, f)), "tags": ",".join(sorted(p.tags))}
    if p.is_deprecated:
        d["deprecated"] = f"{p.deprecated_note}|{tuple(p.deprecated_version)}|{tuple(p.deprecated_removal_version)}"
    t = p.type
    if t in {"BOOLEAN", "INT", "FLOAT"}:
        conv = {"BOOLEAN": lambda v: str(int(v)), "INT": str, "FLOAT": bits}[t]
        d["default"] = conv(p.default)
        if p.is_array:
            d["array"] = f"{p.array_length} {tuple(p.array_dimensions)}"
            d["default_array"] = ",".join(conv(v) for v in p.default_array)
        if t != "BOOLEAN":
            d["range"] = " ".join(conv(v) for v in (p.hard_min, p.hard_max, p.soft_min, p.soft_max))
            d["step"] = conv(p.step)
        if t == "FLOAT":
            d["precision"] = str(p.precision)
    elif t == "STRING":
        d["default"] = p.default
        d["length_max"] = str(p.length_max)
    elif t == "ENUM":
        d["items"] = items(p.enum_items_static)
        if not p.is_enum_flag:
            d["default"] = p.default
        else:
            d["default"] = ",".join(sorted(p.default_flag))
        if any(not i.identifier for i in p.enum_items_static_ui):
            d["ui"] = items(p.enum_items_static_ui)
    else:
        d["fixed_type"] = ident(p.fixed_type)
    line(path, d)


def line(path, d):
    out.append(path + "".join(f"\t{k}={v if k in {'items', 'ui'} else esc(v)}" for k, v in d.items()))


out = []
for name in sorted(dir(bpy.types)):
    cls = getattr(bpy.types, name)
    s = getattr(cls, "bl_rna", None)
    if s is None or any(x in name for x in ("_OT_", "_PT_", "_MT_", "_HT_", "_UL_", "_GT_", "_GGT_", "_AST_", "_FH_")):
        continue
    inherited = {p.as_pointer() for p in s.base.properties} if s.base else set()
    funcs = {f.as_pointer() for f in s.base.functions} if s.base else set()
    # Node types define properties of their own when they are registered; Python's are left out.
    own = [p for p in s.properties if (not p.is_runtime or "Node" in name) and p.as_pointer() not in inherited]
    own_funcs = [f for f in s.functions if f.as_pointer() not in funcs]
    line(s.identifier, {
        "name": s.name, "description": s.description, "context": s.translation_context, "base": ident(s.base),
        "nested": ident(s.nested), "name_property": ident(s.name_property),
        "tags": ",".join(t.identifier for t in s.property_tags),
        "properties": ",".join(p.identifier for p in own), "functions": ",".join(f.identifier for f in own_funcs)})
    for p in own:
        if p.identifier != "rna_type" or not s.base:
            prop(p, f"{s.identifier}.{p.identifier}")
    for f in own_funcs:
        path = f"{s.identifier}.{f.identifier}()"
        line(path, {"description": f.description, "parameters": ",".join(p.identifier for p in f.parameters),
                    "flags": ",".join(k for k in ("is_registered", "is_registered_optional", "use_self",
                                                  "use_self_type") if getattr(f, k))})
        for p in f.parameters:
            prop(p, f"{path}.{p.identifier}")
with open(sys.argv[sys.argv.index("--") + 1], "wb") as fh:
    fh.write(zstandard.ZstdCompressor(level=19).compress(("\n".join(out) + "\n").encode()))
print("wrote", len(out), "lines")
