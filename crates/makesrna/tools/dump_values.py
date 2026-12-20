# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes every value the original reads through RNA from a file, for `tests/values.rs`.

    blender.exe -b --factory-startup FILE.blend --python dump_values.py -- OUT.txt.zst

A line per value: the path from `bpy.data`, a tab, the value; and for each struct (`@path`) the
path the original gives from its ID to it. Data that belongs to each ID is gone
into; pointers to other IDs give their names. Of long collections only the first items are read, and
the first of every type.

`@ro` after a property: it can't be changed now, though its definition doesn't say so. `@menu`: the
items an enum has now (identifier, name and icon), when they aren't those of its definition.
"""

import re
import struct
import sys

import bpy
import mathutils
import zstandard

ITEMS = 4  # of each collection
MOST = 2000  # looked through for other types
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


# Icons after the last one are pictures made while the program runs, numbered as they come: -1.
LAST_ICON = max(i.value for i in bpy.types.UILayout.bl_rna.functions["label"].parameters["icon"].enum_items)
# Asking for the items of these, or whether they can be changed, stops the program without a window.
NO_MENU = {"Region.active_panel_category"}
NO_LOCK = {"Region.search_filter"}


def menu(data, p, v):
    """The items an enum has now: asking for one that doesn't exist names them all."""
    if f"{data.bl_rna.identifier}.{p.identifier}" in NO_MENU:
        return None
    bad = "\x01"
    try:
        setattr(data, p.identifier, {bad} if p.is_enum_flag else bad)
    except TypeError as e:
        found = str(e).partition(" not found in (")
        if not found[1]:
            return None
        items = re.findall(r"'((?:[^'\\\\]|\\\\.)*)'", found[2])
    except Exception:  # read-only
        return None
    if items == [i.identifier for i in p.enum_items_static if i.identifier]:
        return None
    ui = bpy.types.UILayout
    icon = [ui.enum_item_icon(data, p.identifier, i) for i in items]
    return ";".join(f"{i}|{esc(ui.enum_item_name(data, p.identifier, i))}|{n if n <= LAST_ICON else -1}" for i, n in zip(items, icon))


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
        known = f"{data.bl_rna.identifier}.{name}" not in NO_LOCK
        if known and not p.is_readonly and data.is_property_readonly(name):
            out.append(f"{here}@ro\t1")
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
            types = set()
            for i, x in enumerate(v):
                new = type(x) not in types
                types.add(type(x))
                if i >= MOST:
                    break
                if i >= ITEMS and not new:
                    continue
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
            if p.type == "ENUM" and (items := menu(data, p, v)) is not None:
                out.append(f"{here}@menu\t{items}")


for coll in bpy.data.bl_rna.properties:
    if coll.type != "COLLECTION" or coll.identifier == "all_ids":
        continue
    for x in getattr(bpy.data, coll.identifier):
        if is_id(x):
            walk(x, x, f'{coll.identifier}["{esc(x.name)}"]', 0, set())
with open(sys.argv[sys.argv.index("--") + 1], "wb") as fh:
    fh.write(zstandard.ZstdCompressor(level=19).compress(("\n".join(out) + "\n").encode()))
print("wrote", len(out), "values")
