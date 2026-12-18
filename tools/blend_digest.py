# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What Blender reads from .blend files, as flat lists of checks, to compare two files' data.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python blend_digest.py -- OUT_DIR LIST.txt

LIST.txt holds lines `KEY<TAB>PATH`. For each, Blender opens PATH and the script writes
OUT_DIR/KEY.json: {"path.to.property": value, ...} over every data-block of every bpy.data
collection, walked through RNA (nested structs to a fixed depth, ID pointers by name, long
collections by length and a hash of their values, mesh attributes by a hash of their arrays).
Each file is written as soon as it is done, so a crash on one file leaves the others' results.
"""

import hashlib
import json
import math
import os
import struct
import sys

import bpy

MAX_DEPTH = 5
MAX_ITEMS = 32

# Properties that differ between two loads of the same data, or that load or compute more than
# what the file holds.
SKIP = {
    "rna_type", "session_uid", "is_evaluated", "original", "is_runtime_data", "is_editmode",
    "pixels", "bindcode", "has_data", "is_dirty", "preview", "is_missing", "library_weak_reference",
    "depsgraph", "evaluated_depsgraph_get", "bound_box", "users", "use_extra_user",
    # The file browser's system bookmarks: made at run time from the system and the folder the
    # file was opened from.
    "system_bookmarks",
    # Mesh element collections: covered by the attribute hashes below.
    "vertices", "edges", "polygons", "loops", "loop_triangles", "loop_triangle_polygons",
    "polygon_normals", "vertex_normals", "corner_normals", "normals_domain",
}

# Per type: properties that load external files (relative paths resolve differently for a copy
# of the file saved elsewhere).
TYPE_SKIP = {
    "Image": {"size", "depth", "channels", "is_float", "frame_duration", "resolution"},
    "MovieClip": {"size", "frame_duration", "fps", "frame_start", "frame_offset"},
    "Volume": {"grids"},
    "Sound": {"samplerate", "channels"},
}


def is_id(v):
    return isinstance(v, bpy.types.ID)


def id_ref(v):
    lib = v.library.filepath if getattr(v, "library", None) else ""
    return "ID:%s:%s%s" % (type(v).__name__, v.name, ("@" + lib) if lib else "")


def number(v):
    if isinstance(v, float):
        if math.isnan(v):
            return "nan"
        if math.isinf(v):
            return "inf" if v > 0 else "-inf"
    return v


def plain(v):
    """A JSON value for a simple property value, or None."""
    if v is None:
        return None
    if isinstance(v, (bool, int, float, str)):
        return number(v)
    if isinstance(v, set):
        return sorted(v)
    try:
        seq = list(v)
    except TypeError:
        return None
    out = []
    for x in seq:
        if isinstance(x, (bool, int, float, str)):
            out.append(number(x))
        else:
            try:
                out.append([number(y) for y in x])
            except TypeError:
                return None
    return out


def hash_floats(values):
    h = hashlib.sha1()
    h.update(struct.pack("<%dd" % len(values), *values))
    return h.hexdigest()[:16]


def attribute_digest(out, path, attrs):
    for a in attrs:
        p = '%s["%s"]' % (path, a.name)
        out[p + ".domain"] = a.domain
        out[p + ".data_type"] = a.data_type
        n = len(a.data)
        out[p + ".len"] = n
        for key in ("value", "vector", "color", "color_srgb"):
            try:
                first = getattr(a.data[0], key) if n else None
            except (AttributeError, IndexError):
                continue
            width = len(first) if hasattr(first, "__len__") and not isinstance(first, str) else 1
            if isinstance(first, str):
                break
            buf = [0.0] * (n * width)
            try:
                a.data.foreach_get(key, buf)
            except (TypeError, RuntimeError):
                break
            out[p + "." + key] = hash_floats([float(x) for x in buf])
            break


def walk(out, path, obj, depth, seen):
    try:
        ptr = obj.as_pointer()
    except (AttributeError, ReferenceError):
        return
    if ptr in seen:
        return
    seen.add(ptr)
    if isinstance(obj, bpy.types.Mesh):
        for key in ("vertices", "edges", "polygons", "loops"):
            out[path + "." + key + ".len"] = len(getattr(obj, key))
        # Topology, which the attribute list hides from scripts.
        for key, member, width in (("edges", "vertices", 2), ("loops", "vertex_index", 1), ("polygons", "loop_start", 1)):
            seq = getattr(obj, key)
            buf = [0] * (len(seq) * width)
            try:
                seq.foreach_get(member, buf)
                out["%s.%s.%s" % (path, key, member)] = hash_floats([float(x) for x in buf])
            except (TypeError, RuntimeError):
                out["%s.%s.%s" % (path, key, member)] = "<unreadable>"
        attribute_digest(out, path + ".attributes", obj.attributes)
    skip = TYPE_SKIP.get(type(obj).__name__, ())
    for prop in obj.bl_rna.properties:
        name = prop.identifier
        if name in SKIP or name in skip:
            continue
        p = path + "." + name
        try:
            v = getattr(obj, name)
        except Exception:  # noqa: BLE001 - any failure to read is recorded, not fatal
            out[p] = "<unreadable>"
            continue
        if prop.type == "POINTER":
            if v is None:
                out[p] = None
            elif is_id(v):
                out[p] = id_ref(v)
            elif depth < MAX_DEPTH:
                walk(out, p, v, depth + 1, seen)
        elif prop.type == "COLLECTION":
            try:
                items = list(v)
            except Exception:  # noqa: BLE001
                out[p] = "<unreadable>"
                continue
            out[p + ".len"] = len(items)
            if items and all(is_id(x) for x in items):
                out[p] = [id_ref(x) for x in items]
            elif depth < MAX_DEPTH:
                for i, x in enumerate(items[:MAX_ITEMS]):
                    if x is None:
                        continue
                    if is_id(x):
                        out["%s[%d]" % (p, i)] = id_ref(x)
                    else:
                        walk(out, "%s[%d]" % (p, i), x, depth + 1, seen)
        else:
            pv = plain(v)
            if pv is not None or v is None:
                out[p] = pv


def digest_file():
    out = {}
    for coll_name in sorted(dir(bpy.data)):
        # `all_ids` repeats every other collection.
        if coll_name.startswith("_") or coll_name == "all_ids":
            continue
        try:
            coll = getattr(bpy.data, coll_name)
        except Exception:  # noqa: BLE001
            continue
        if not isinstance(coll, bpy.types.bpy_prop_collection):
            continue
        try:
            ids = [x for x in coll if is_id(x)]
        except Exception:  # noqa: BLE001
            continue
        out["data.%s.len" % coll_name] = len(ids)
        for idb in ids:
            path = 'data.%s["%s"]' % (coll_name, idb.name_full)
            try:
                walk(out, path, idb, 0, set())
            except Exception as e:  # noqa: BLE001 - a data-block that fails to read is a result
                out[path + ".<error>"] = type(e).__name__
    return out


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    out_dir, listing = argv[0], argv[1]
    os.makedirs(out_dir, exist_ok=True)
    with open(listing, encoding="utf-8") as f:
        jobs = [line.rstrip("\n").split("\t", 1) for line in f if "\t" in line]
    for key, path in jobs:
        target = os.path.join(out_dir, key + ".json")
        if os.path.exists(target):
            continue
        try:
            bpy.ops.wm.open_mainfile(filepath=path, load_ui=True)
            result = {"ok": True, "checks": digest_file()}
        except Exception as e:  # noqa: BLE001 - a file Blender refuses is a result too
            result = {"ok": False, "error": str(e), "checks": {}}
        with open(target + ".tmp", "w", encoding="utf-8") as f:
            json.dump(result, f, sort_keys=True, default=str)
        os.replace(target + ".tmp", target)


main()
