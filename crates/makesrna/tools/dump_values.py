# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes every value the original reads through RNA from a file, for `tests/values.rs`.

    blender.exe -b --factory-startup FILE.blend --python dump_values.py -- OUT.txt.zst

A line per value: the path from `bpy.data`, a tab, the value; and for each struct (`@path`) the
path the original gives from its ID to it. Data that belongs to each ID is gone
into; pointers to other IDs give their names. Of long collections only the first items are read.
"""

import struct
import sys

import bpy
import mathutils
import zstandard

ITEMS = 4  # of each collection
DEPTH = 8
# Where this program is says nothing about the file.
PROGRAM = bpy.path.native_pathsep(bpy.app.binary_path).rpartition("\\")[0] or "/no program"
out = []


def esc(s):
    return str(s).replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n")


def bits(x):
    return struct.pack(">f", x).hex()


def flat(v):
    if isinstance(v, mathutils.Matrix):  # shown by row, kept by column
        v = [x for c in v.col for x in c]
    for x in v:
        if hasattr(x, "__len__"):
            yield from flat(x)
        else:
            yield x


def value(p, v):
    t = p.type
    if t in {"BOOLEAN", "INT", "FLOAT"}:
        conv = {"BOOLEAN": lambda x: str(int(x)), "INT": str, "FLOAT": bits}[t]
        if not p.is_array:
            return conv(v)
        # Pixels and alike: only how many there are.
        return f"{len(v)} values" if len(v) > 64 else ",".join(conv(x) for x in flat(v))
    if t == "ENUM":
        return ",".join(sorted(v)) if p.is_enum_flag else v
    return esc((v if isinstance(v, str) else v.decode("latin-1")).replace(PROGRAM, "<program>"))


def is_id(x):
    return isinstance(x, bpy.types.ID)


def walk(data, owner, path, depth, seen):
    key = (data.as_pointer(), type(data))
    if key in seen:
        return
    seen.add(key)
    try:
        out.append(f"{path}.@path\t{esc(data.path_from_id())}")
    except ValueError:  # it has none
        out.append(f"{path}.@path\t!")
    for p in data.bl_rna.properties:
        name = p.identifier
        # A session numbers its IDs as it meets them.
        if name in {"rna_type", "session_uid"} or (p.is_runtime and not isinstance(data, bpy.types.Node)):
            continue
        here = f"{path}.{name}"
        try:
            v = getattr(data, name)
        except Exception as e:  # what has no value here says so
            out.append(f"{here}\t!{type(e).__name__}")
            continue
        if p.type == "POINTER":
            if v is None:
                out.append(f"{here}\tNone")
            elif is_id(v) and not v.is_embedded_data:
                out.append(f"{here}\t{type(v).bl_rna.identifier}:{esc(v.name)}")
            else:
                out.append(f"{here}\t<{v.bl_rna.identifier}>")
                if depth < DEPTH and v.id_data == owner or is_id(v):
                    walk(v, v if is_id(v) else owner, here, depth + 1, seen)
        elif p.type == "COLLECTION":
            out.append(f"{here}\tlen {len(v)}")
            for i, x in enumerate(v):
                if i >= ITEMS:
                    break
                if x is None:
                    out.append(f"{here}[{i}]\tNone")
                elif is_id(x):
                    out.append(f"{here}[{i}]\t{type(x).bl_rna.identifier}:{esc(x.name)}")
                else:
                    out.append(f"{here}[{i}]\t<{x.bl_rna.identifier}>")
                    if depth < DEPTH:
                        walk(x, owner, f"{here}[{i}]", depth + 1, seen)
        else:
            out.append(f"{here}\t{value(p, v)}")


for coll in bpy.data.bl_rna.properties:
    if coll.type != "COLLECTION" or coll.identifier == "all_ids":
        continue
    for x in getattr(bpy.data, coll.identifier):
        if is_id(x):
            walk(x, x, f'{coll.identifier}["{esc(x.name)}"]', 0, set())
with open(sys.argv[sys.argv.index("--") + 1], "wb") as fh:
    fh.write(zstandard.ZstdCompressor(level=19).compress(("\n".join(out) + "\n").encode()))
print("wrote", len(out), "values")
