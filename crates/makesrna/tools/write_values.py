# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes every property once through RNA and notes what changed, for `tests/writes.rs`.

    blender.exe -b --factory-startup EVERYTHING.blend --python write_values.py -- OUT.txt.zst

A line per write: the path of the data, the property, what was written, and every property of the
data with another value than before, as `name=value`. Each property is written on the first data
that has it, the same one the test goes to, and put back as it was afterwards.
"""

import os
import sys

import bpy
import zstandard

HERE = os.path.dirname(os.path.abspath(__file__))
# The walk and the way values are written down are those of dump_values.py.
source = open(os.path.join(HERE, "dump_values.py"), encoding="utf-8").read()
exec(compile(source[:source.index("for coll in bpy.data.bl_rna.properties:")], "dump_values.py", "exec"))

# Windows, the user's settings and what reads files are left alone.
NOT = {"screens", "window_managers", "workspaces", "libraries", "fonts", "sounds", "movieclips", "cache_files", "volumes"}
# Writing these does far more than change the data, or asks for files or windows.
SKIP = {
    "ID.name", "Scene.frame_current", "Scene.frame_float", "Scene.frame_subframe", "RenderSettings.engine", "Image.filepath",
    "Image.filepath_raw", "Image.source", "Image.pixels", "ImagePreview.image_pixels", "ImagePreview.icon_pixels",
    "ImagePreview.image_pixels_float", "ImagePreview.icon_pixels_float",
    # These stop the original in this file: caches without a file on disk, faces without their corners.
    "PointCache.use_disk_cache", "PointCacheItem.use_disk_cache", "MeshPolygon.vertices", "MeshPolygon.loop_start",
}
SAFE = {"BOOLEAN", "INT", "FLOAT", "STRING", "ENUM"}
done = set()
lines = []


def owner_of(srna, name):
    while srna.base and name in srna.base.properties:
        srna = srna.base
    return srna.identifier


def snapshot(data):
    out = {}
    for p in data.bl_rna.properties:
        if p.type in SAFE and p.identifier not in {"rna_type", "session_uid"}:
            try:
                out[p.identifier] = value(p, getattr(data, p.identifier))
            except Exception:
                out[p.identifier] = "!"
    return out


def tries(p, v):
    """New values: one step away, and far outside of what is allowed."""
    if p.type == "BOOLEAN":
        return [[not x for x in flat(v)] if p.is_array else not v]
    if p.type in {"INT", "FLOAT"}:
        if p.is_array and len(v) > 64:
            return []
        step = 1 if p.type == "INT" else 0.5
        far = 10**9 if p.type == "INT" else 1e9
        news = [lambda x: x + step, lambda x: far, lambda x: -far]
        return [[f(x) for x in flat(v)] if p.is_array else f(v) for f in news]
    if p.type == "STRING":
        return ["A\u00e9 longer text \u2603 " * 3] if isinstance(v, str) else []
    items = [i.identifier for i in p.enum_items if i.identifier]
    if p.is_enum_flag:
        return [set(items), set()]
    return [i for i in items if i != v][:2]


def written(p, v):
    if p.type == "ENUM":
        return ",".join(sorted(v)) if p.is_enum_flag else v
    if p.type == "STRING":
        return esc(v)
    conv = {"BOOLEAN": lambda x: str(int(x)), "INT": str, "FLOAT": bits}[p.type]
    return ",".join(map(conv, v)) if p.is_array else conv(v)


def assign(data, p, v):
    old = getattr(data, p.identifier)
    if p.is_array and len(v) and hasattr(old[0], "__len__"):  # several dimensions
        v = [v[i:i + len(old[0])] for i in range(0, len(v), len(old[0]))]
        if hasattr(old, "col"):  # kept by column
            v = list(zip(*v))
    setattr(data, p.identifier, v)


def visit(data, path):
    for p in data.bl_rna.properties:
        name = p.identifier
        key = f"{owner_of(data.bl_rna, name)}.{name}"
        if key in done or key in SKIP or p.is_readonly or p.type not in SAFE or (p.is_runtime and not isinstance(data, bpy.types.Node)):
            continue
        try:
            if data.is_property_readonly(name):
                continue
            old = getattr(data, name)
            old = list(flat(old)) if p.is_array else set(old) if p.type == "ENUM" and p.is_enum_flag else old
        except Exception:
            continue
        done.add(key)
        for new in tries(p, old):
            before = snapshot(data)
            try:
                assign(data, p, new)
            except (TypeError, ValueError, AttributeError, OverflowError):
                continue  # not one of the items it has now
            after = snapshot(data)
            changed = "\x1f".join(f"{k}={v}" for k, v in after.items() if before.get(k) != v)
            lines.append(f"{path}\t{name}\t{written(p, new)}\t{changed}")
        try:
            assign(data, p, old)
        except Exception:
            pass


def go(data, owner, path, depth, seen):
    key = (data.as_pointer(), type(data))
    if key in seen:
        return
    seen.add(key)
    visit(data, path)
    for p in data.bl_rna.properties:
        name = p.identifier
        if name == "rna_type" or p.is_runtime or p.type not in {"POINTER", "COLLECTION"}:
            continue
        try:
            v = getattr(data, name)
        except Exception:
            continue
        if p.type == "POINTER":
            if v is not None and (not is_id(v) or v.is_embedded_data) and (depth < DEPTH and v.id_data == owner or is_id(v)):
                go(v, v if is_id(v) else owner, f"{path}.{name}", depth + 1, seen)
        else:
            types = set()
            for i, x in enumerate(v):
                new = type(x) not in types
                types.add(type(x))
                if i >= MOST:
                    break
                if x is not None and (i < ITEMS or new) and not is_id(x) and depth < DEPTH:
                    go(x, owner, f"{path}.{name}[{i}]", depth + 1, seen)


for coll in bpy.data.bl_rna.properties:
    if coll.type != "COLLECTION" or coll.identifier == "all_ids" or coll.identifier in NOT:
        continue
    for x in list(getattr(bpy.data, coll.identifier)):
        if is_id(x):
            go(x, x, f'{coll.identifier}["{esc(x.name)}"]', 0, set())
with open(sys.argv[sys.argv.index("--") + 1], "wb") as fh:
    fh.write(zstandard.ZstdCompressor(level=19).compress(("\n".join(lines) + "\n").encode()))
print("wrote", len(lines), "writes of", len(done), "properties")
