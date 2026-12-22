# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What Blender reads from .blend files, as flat lists of checks, to compare two files' data.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python blend_digest.py -- OUT_DIR LIST.txt [eval]

LIST.txt holds lines `KEY<TAB>PATH`. For each, Blender opens PATH and the script writes
OUT_DIR/KEY.json: {"path.to.property": value, ...} over every data-block of every bpy.data
collection, walked through RNA (nested structs to a fixed depth, ID pointers by name, the node
trees and collections embedded in an ID as part of it, custom properties with their interface
data, long collections by length and their first items, geometry attributes by a hash of their
arrays). "structs" names the RNA type behind each path, to count differences by struct.
Each file is written as soon as it is done, so a crash on one file leaves the others' results.
After that the objects are evaluated and their final meshes' counts and sums go to
OUT_DIR/KEY.eval.json (a file whose evaluation crashes Blender still has its data compared).
"""

import hashlib
import json
import math
import os
import struct
import sys

import bpy

MAX_DEPTH = 6
MAX_ITEMS = 2000
# Long lists of the same small thing: the first few show a wrong conversion.
FEW_ITEMS = {"particles": 8, "hair_keys": 8, "points": 64, "bezier_points": 64, "data": 64, "keyframe_points": 64}
# Types whose embedded node tree or collection is walked as part of them.
EMBEDDING = {"Scene", "Material", "World", "Light", "PointLight", "SunLight", "SpotLight", "AreaLight", "Texture",
             "FreestyleLineStyle"}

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
    # The open trees can be ones that are gone, and reading them crashes.
    "SpaceNodeEditor": {"path", "node_tree", "edit_tree"},
    # Random numbers drawn while opening: the ids of nodes inside groups (and so the order of the
    # bakes named by them), and the cache folder of fluids.
    "NodesModifierBake": {"bake_id", "node"},
    "FluidDomainSettings": {"cache_directory"},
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


def custom_value(v):
    """A custom property's value as JSON."""
    if isinstance(v, (bool, int, float, str)) or v is None:
        return number(v)
    if is_id(v):
        return id_ref(v)
    if isinstance(v, bytes):
        return v.hex()
    if hasattr(v, "to_dict"):
        return {str(k): custom_value(x) for k, x in v.to_dict().items()}
    if isinstance(v, dict):
        return {str(k): custom_value(x) for k, x in v.items()}
    try:
        return [custom_value(x) for x in v]
    except TypeError:
        return str(type(v).__name__)


def flat(out, path, v):
    """Nested custom properties as one check per value."""
    if isinstance(v, dict):
        out[path + ".len"] = len(v)
        for k, x in v.items():
            flat(out, '%s["%s"]' % (path, k), x)
    else:
        out[path] = v


def custom_digest(out, path, obj):
    """Custom properties (`obj["name"]`) and their interface data, where the type has them."""
    try:
        keys = list(obj.keys())
    except (TypeError, AttributeError):
        return
    for k in keys:
        try:
            flat(out, '%s["%s"]' % (path, k), custom_value(obj[k]))
        except Exception:  # noqa: BLE001
            out['%s["%s"]' % (path, k)] = "<unreadable>"
        try:
            flat(out, '%s["%s"].ui' % (path, k), custom_value(obj.id_properties_ui(k).as_dict()))
        except Exception:  # noqa: BLE001 - not every kind has interface data
            pass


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


def walk(out, path, obj, depth, seen, structs):
    try:
        ptr = (obj.as_pointer(), obj.bl_rna.identifier)
    except (AttributeError, ReferenceError):
        return
    if ptr in seen:
        return
    seen.add(ptr)
    structs[path] = obj.bl_rna.identifier
    custom_digest(out, path, obj)
    attributes = getattr(obj, "attributes", None)
    if type(attributes).__name__.startswith("AttributeGroup") and not isinstance(obj, bpy.types.Mesh):
        attribute_digest(out, path + ".attributes", attributes)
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
        if name in SKIP or name in skip or (name == "attributes" and attributes is not None):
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
                if getattr(v, "is_embedded_data", False) and type(obj).__name__ in EMBEDDING:
                    walk(out, p, v, 1, seen, structs)
            elif depth < MAX_DEPTH:
                walk(out, p, v, depth + 1, seen, structs)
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
                for i, x in enumerate(items[:FEW_ITEMS.get(name, MAX_ITEMS)]):
                    if x is None:
                        continue
                    if is_id(x):
                        out["%s[%d]" % (p, i)] = id_ref(x)
                    else:
                        walk(out, "%s[%d]" % (p, i), x, depth + 1, seen, structs)
        else:
            pv = plain(v)
            if pv is not None or v is None:
                out[p] = pv


def digest_file():
    out, structs = {}, {}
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
        out["data.%s.<order>" % coll_name] = [x.name_full for x in ids]
        for idb in ids:
            path = 'data.%s["%s"]' % (coll_name, idb.name_full)
            try:
                walk(out, path, idb, 0, set(), structs)
            except Exception as e:  # noqa: BLE001 - a data-block that fails to read is a result
                out[path + ".<error>"] = type(e).__name__
    return out, structs


def digest_evaluated():
    """The objects of each scene's view layers as evaluated: counts and sums of the final meshes."""
    out = {}
    depsgraph = bpy.context.evaluated_depsgraph_get()
    for ob in bpy.context.view_layer.objects:
        path = 'data.objects["%s"].<evaluated>' % ob.name_full
        out[path + ".matrix_world"] = [number(x) for row in ob.evaluated_get(depsgraph).matrix_world for x in row]
        if ob.type not in {"MESH", "CURVE", "SURFACE", "FONT", "META"}:
            continue
        try:
            ev = ob.evaluated_get(depsgraph)
            me = ev.to_mesh()
        except RuntimeError as e:
            out[path] = type(e).__name__
            continue
        if me is None:
            out[path] = None
            continue
        out[path + ".counts"] = [len(me.vertices), len(me.edges), len(me.polygons), len(me.loops)]
        total = [0.0] * 6
        for v in me.vertices:
            for i in range(3):
                total[i] += v.co[i]
                total[3 + i] += abs(v.co[i])
        out[path + ".position_sums"] = [number(round(x, 4)) for x in total]
        normals = [0.0] * 6
        for c in me.corner_normals:
            for i in range(3):
                normals[i] += c.vector[i]
                normals[3 + i] += abs(c.vector[i])
        out[path + ".normal_sums"] = [number(round(x, 3)) for x in normals]
        out[path + ".smooth_faces"] = sum(1 for p in me.polygons if p.use_smooth)
        ev.to_mesh_clear()
    return out


def open_file(path):
    try:
        bpy.ops.wm.open_mainfile(filepath=path, load_ui=True)
    except RuntimeError:
        # Errors reported while reading; the file can be open all the same.
        if os.path.normcase(bpy.data.filepath) != os.path.normcase(path):
            raise


def write(target, result):
    with open(target + ".tmp", "w", encoding="utf-8") as f:
        json.dump(result, f, sort_keys=True, default=str)
    os.replace(target + ".tmp", target)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    out_dir, listing = argv[0], argv[1]
    evaluate = "eval" in argv[2:]
    os.makedirs(out_dir, exist_ok=True)
    with open(listing, encoding="utf-8") as f:
        jobs = [line.rstrip("\n").split("\t", 1) for line in f if "\t" in line]
    for key, path in jobs:
        target = os.path.join(out_dir, key + ".json")
        if os.path.exists(target):
            continue
        try:
            open_file(path)
            if key.endswith(".resaved"):
                # What a file that this Blender saved itself reads as (PATH is a copy).
                bpy.context.preferences.filepaths.save_version = 0
                bpy.ops.wm.save_mainfile()
                open_file(path)
            checks, structs = digest_file()
            result = {"ok": True, "checks": checks, "structs": structs}
        except Exception as e:  # noqa: BLE001 - a file Blender refuses is a result too
            result = {"ok": False, "error": str(e), "checks": {}}
        write(target, result)
        if result["ok"] and evaluate:
            try:
                checks = digest_evaluated()
            except Exception as e:  # noqa: BLE001
                checks = {"<evaluated>": type(e).__name__}
            write(os.path.join(out_dir, key + ".eval.json"), {"checks": checks})


main()
