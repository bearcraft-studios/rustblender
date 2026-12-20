# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What Blender's mesh operators make of some test meshes, as the oracle for `crates/bmesh`.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python bmesh_reference.py -- ops OUT.json.gz [NAMES]
    blender -b --factory-startup --python-exit-code 1 --python bmesh_reference.py -- some OUT.json.gz
    blender -b --factory-startup --python-exit-code 1 --python bmesh_reference.py -- times OUT.json [VERTS...]

`ops`: {"meshes": {name: mesh}, "cases": [case, ...]}. NAMES picks operators (comma separated). `some`: a quarter of the cases, without the largest, which is what
the repository has.

A mesh has its arrays as they are in memory: "v" positions, "e" the ends of edges, "fs" face sizes,
"cv" and "ce" the vertices and edges of corners; "a" every other attribute as [name, domain, type,
values], one value where all are the same; "dg" the vertex groups of each vertex. Floats are the
hexadecimal bytes of 32 bit floats, everything else lists of numbers.

A case is {"op", "in": mesh, "args", "mesh": the result, "vn" and "fn": normals of vertices and faces,
"out": the output slots, "h": the selection history, "err": the message if it failed}. "u" marks an
operator whose order of new elements is different in every run: the original goes through a table
hashed by memory addresses there. Elements are written as "v3", "e0", "f2"; "v*" means all.

`times`: seconds Blender needs for the big steps on grids of the given numbers of vertices.
"""

import gzip
import json
import math
import random
import struct
import sys
import time

import bmesh
import bpy
from mathutils import Matrix, Vector

TYPES = {
    "FLOAT": ("value", 1, "f"),
    "INT": ("value", 1, "i"),
    "FLOAT_VECTOR": ("vector", 3, "f"),
    "FLOAT_COLOR": ("color", 4, "f"),
    "BYTE_COLOR": ("color_srgb", 4, "b"),
    "BOOLEAN": ("value", 1, "i"),
    "FLOAT2": ("vector", 2, "f"),
    "INT8": ("value", 1, "i"),
    "INT16_2D": ("value", 2, "i"),
    "INT32_2D": ("value", 2, "i"),
    "QUATERNION": ("value", 4, "f"),
    "FLOAT4X4": ("value", 16, "f"),
}
SHAPE = {"position", ".edge_verts", ".corner_vert", ".corner_edge"}


def floats(values):
    return struct.pack("<%df" % len(values), *values).hex()


def attribute(attr):
    prop, n, kind = TYPES[attr.data_type]
    # Held as one value for all, which new elements then have too. Looking at the values ends that.
    is_single = attr.storage_type == "SINGLE"
    size = len(attr.data)
    values = [0.0 if kind != "i" else 0] * (size * n)
    if attr.data_type == "BOOLEAN":
        values = [False] * size
    attr.data.foreach_get(prop, values)
    if kind == "b":
        values = [round(v * 255.0) for v in values]
    elif kind == "i":
        values = [int(v) for v in values]
    if size > 1 and values == values[:n] * size:
        values = values[:n]
    out = [attr.name, attr.domain, attr.data_type, floats(values) if kind == "f" else values]
    return [*out, "SINGLE"] if size > 1 and is_single else out


def dump(me):
    """A mesh as the fixture has it."""
    out = {}
    co = [0.0] * (len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    out["v"] = floats(co)
    edges = [0] * (len(me.edges) * 2)
    me.edges.foreach_get("vertices", edges)
    out["e"] = edges
    out["fs"] = [p.loop_total for p in me.polygons]
    out["cv"] = [c.vertex_index for c in me.loops]
    out["ce"] = [c.edge_index for c in me.loops]
    out["a"] = [attribute(a) for a in me.attributes if a.name not in SHAPE]
    groups = [[x for g in v.groups for x in (g.group, floats([g.weight]))] for v in me.vertices]
    if any(groups):
        out["dg"] = groups
    return out


# The meshes.


def short(x):
    """Near `x`, with few digits in binary: the fixture gets smaller."""
    return round(x * 256.0) / 256.0


def decorate(me, seed, level):
    """Gives a mesh layers of many kinds, materials, marks and a selection."""
    rng = random.Random(seed)
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.faces.ensure_lookup_table()
    if level >= 1:
        for n in range(2 if level > 1 else 1):
            uv = bm.loops.layers.uv.new("UVMap" if n == 0 else "Second")
            for f in bm.faces:
                # Islands: a third of the faces have their own place.
                shift = rng.choice([0.0, 0.0, 2.0])
                for loop in f.loops:
                    co = loop.vert.co
                    loop[uv].uv = (short(co.x * 0.3 + co.z * 0.11 + shift), short(co.y * 0.3 - co.z * 0.07 + n))
        mat = bm.faces.layers.int.new("part")
        for f in bm.faces:
            f[mat] = rng.randrange(5)
            f.material_index = rng.randrange(3)
            f.smooth = rng.random() < 0.6
    if level >= 2:
        col = bm.loops.layers.color.new("Col")
        fcol = bm.loops.layers.float_color.new("Light")
        flag = bm.loops.layers.bool.new("flag")
        for f in bm.faces:
            for loop in f.loops:
                loop[col] = [rng.randrange(0, 256, 17) / 255.0 for _ in range(4)]
                loop[fcol] = [rng.randrange(33) / 16.0 for _ in range(4)]
                loop[flag] = rng.random() < 0.3
        weight = bm.verts.layers.float.new("weight")
        number = bm.verts.layers.int.new("number")
        vec = bm.verts.layers.float_vector.new("flow")
        deform = bm.verts.layers.deform.new()
        for v in bm.verts:
            v[weight] = short(rng.random())
            v[number] = rng.randrange(-50, 50)
            v[vec] = [short(rng.uniform(-1.0, 1.0)) for _ in range(3)]
            for g in range(3):
                if rng.random() < 0.6:
                    v[deform][g] = short(rng.random())
        crease = bm.edges.layers.float.new("crease_edge")
        bevel = bm.edges.layers.float.new("bevel_weight_edge")
        corner = bm.verts.layers.float.new("crease_vert")
        for e in bm.edges:
            e[crease] = rng.choice([0.0, 0.0, 1.0, short(rng.random())])
            e[bevel] = rng.choice([0.0, 0.0, short(rng.random())])
            e.seam = rng.random() < 0.2
            e.smooth = rng.random() < 0.8
        for v in bm.verts:
            v[corner] = rng.choice([0.0, 0.0, 0.5])
    if level >= 3 and bm.faces:
        bm.select_mode = {"FACE"}
        start = rng.choice(bm.faces[:])
        region = {start} | {f for e in start.edges for f in e.link_faces}
        for f in region:
            f.select_set(True)
        hidden = [f for f in bm.faces if not f.select and not any(v.select for v in f.verts)]
        if hidden:
            rng.choice(hidden).hide_set(True)
    bm.to_mesh(me)
    bm.free()


def grid(nx, ny, jitter=0.0, seed=0):
    rng = random.Random(seed)
    verts = [
        (
            x + rng.uniform(-jitter, jitter),
            y + rng.uniform(-jitter, jitter),
            rng.uniform(-jitter, jitter) * 2.0,
        )
        for y in range(ny + 1)
        for x in range(nx + 1)
    ]
    w = nx + 1
    faces = [(y * w + x, y * w + x + 1, y * w + w + x + 1, y * w + w + x) for y in range(ny) for x in range(nx)]
    return verts, [], faces


def tube(n, rows, jitter=0.0, closed=False, seed=0):
    rng = random.Random(seed)
    verts = []
    for r in range(rows + (0 if closed else 1)):
        for i in range(n):
            a = 2.0 * math.pi * i / n
            if closed:
                b = 2.0 * math.pi * r / rows
                d = 2.0 + 0.7 * math.cos(b)
                co = (d * math.cos(a), d * math.sin(a), 0.7 * math.sin(b))
            else:
                co = (math.cos(a), math.sin(a), r * 0.6)
            verts.append(tuple(c + rng.uniform(-jitter, jitter) for c in co))
    total = len(verts)
    faces = [
        (r * n + i, r * n + (i + 1) % n, ((r + 1) * n + (i + 1) % n) % total, ((r + 1) * n + i) % total)
        for r in range(rows)
        for i in range(n)
    ]
    return verts, [], faces


CUBE = (
    [(-1, -1, -1), (-1, -1, 1), (-1, 1, -1), (-1, 1, 1), (1, -1, -1), (1, -1, 1), (1, 1, -1), (1, 1, 1)],
    [],
    [(0, 1, 3, 2), (2, 3, 7, 6), (6, 7, 5, 4), (4, 5, 1, 0), (2, 6, 4, 0), (7, 3, 1, 5)],
)


def ngons():
    """Concave and convex faces of many sizes, one on another's hole, some flat and some not."""
    verts = [
        (0, 0, 0), (3, 0, 0), (3, 1, 0), (1, 1, 0.1), (1, 3, 0), (0, 3, 0),
        (3, 3, 0), (4, 2, 0.3), (5, 3, 0), (5, 0, 0.2), (2, 2, 0), (1, 4, 0),
        (0.5, 5, 0), (2.5, 5, 0.4), (3, 4, 0), (-1, 1, 0), (-1.5, 2, 0.2), (-1, 3, 0), (0, 1.5, 0),
        (4, 4, 0), (4.5, 5, 0),
    ]
    faces = [
        (0, 1, 2, 3, 4, 5, 18),
        (3, 2, 7, 6, 10),
        (1, 9, 8, 7, 2),
        (3, 10, 6, 4),
        (4, 6, 14, 13, 12, 11),
        (5, 4, 11),
        (18, 5, 17, 16, 15),
        (0, 18, 15),
        (6, 7, 8, 19),
        (6, 19, 14),
        (14, 19, 20),
    ]
    return verts, [], faces


def odd():
    """Three faces on an edge, two fans on one vertex, wire, loose vertices and doubles."""
    verts = [
        (0, 0, 0), (0, 1, 0), (1, 0, 0), (1, 1, 0), (-1, 0, 0.5), (-1, 1, 0.5), (0.3, 0, 1), (0.2, 1, 1),
        (2, 1, 0), (2, 2, 0.5), (1, 2, 0.5),
        (3, 0, 0), (3.5, 0.2, 0), (4, 0, 0.5), (4, 1, 0), (3, 1, 0),
        (5, 5, 5), (-3, 2, 1),
        (1, 0, 0.0001), (2, 0, 0), (1.5, -1, 0),
        (6, 0, 0), (7, 0, 0), (7, 1, 0), (6, 1, 0),
        (6, 0, 0), (7, 0, 0), (7, 1, 0), (6, 1, 0),
    ]
    edges = [(11, 12), (12, 13), (13, 14), (14, 15), (15, 11), (12, 14), (3, 16)]
    faces = [
        (0, 2, 3, 1), (0, 1, 5, 4), (0, 1, 7, 6),
        (3, 8, 9, 10),
        (18, 20, 19),
        (21, 22, 23, 24), (28, 27, 26, 25),
    ]
    return verts, edges, faces


def doubled():
    """Two sheets one on the other, the upper turned over, with a few vertices off by little."""
    verts, _, faces = grid(3, 2)
    rng = random.Random(8)
    upper = [(x + rng.choice([0, 0, 2e-5]), y, z + rng.choice([0, 1e-5, 3e-4])) for x, y, z in verts]
    n = len(verts)
    return verts + upper, [], faces + [tuple(i + n for i in reversed(f)) for f in faces]


def flat_cuts():
    """A flat sheet with edges that a limited dissolve removes, a step, and vertices on straight edges."""
    verts, _, faces = grid(4, 4)
    verts = [(x, y, 1.0 if x > 3.5 else 0.0) for x, y, z in verts]
    faces = [(a, b, c) if i % 5 == 0 else (a, b, c, d) for i, (a, b, c, d) in enumerate(faces)]
    return verts, [], faces


def rings():
    """Open tubes one over the other, to bridge: two of six sides, one of four, and an open strip."""
    verts, faces, edges = [], [], []
    for n, z, r in ((6, 0.0, 1.0), (6, 1.5, 0.8), (4, 3.0, 1.1)):
        start = len(verts)
        ring, _, sides = tube(n, 1, 0.05, seed=n + int(z))
        verts += [(x * r, y * r, h + z) for x, y, h in ring]
        faces += [tuple(i + start for i in f) for f in sides]
    for x in (4.0, 5.5):
        start = len(verts)
        verts += [(x, y * 0.7, 0.1 * y * y) for y in range(5)]
        edges += [(start + i, start + i + 1) for i in range(4)]
    return verts, edges, faces


def holed():
    """A sheet with holes of four and ten edges, and a wire frame beside it to fill."""
    verts, _, faces = grid(6, 6, 0.1, 21)
    faces = [f for i, f in enumerate(faces) if i not in (7, 15, 16, 21, 22, 28)]
    start = len(verts)
    frame = [(x, 0) for x in range(5)] + [(4, y) for y in range(1, 4)]
    frame += [(x, 3) for x in range(3, -1, -1)] + [(0, y) for y in range(2, 0, -1)]
    verts += [(x + 8.0, y * 1.2, 0.2 * x * y) for x, y in frame]
    n = len(frame)
    edges = [(start + i, start + (i + 1) % n) for i in range(n)]
    return verts, edges, faces


def make(name, parts, level=0, seed=1):
    me = bpy.data.meshes.new(name)
    verts, edges, faces = parts
    me.from_pydata([[round(x * 4096.0) / 4096.0 for x in v] for v in verts], edges, faces)
    decorate(me, seed, level)
    return me


def ico(n, jitter, seed):
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=n, radius=1.0)
    rng = random.Random(seed)
    verts = [tuple(c + rng.uniform(-jitter, jitter) for c in v.co) for v in bm.verts]
    faces = [tuple(v.index for v in f.verts) for f in bm.faces]
    bm.free()
    return verts, [], faces


def monkey():
    bm = bmesh.new()
    bmesh.ops.create_monkey(bm)
    bm.verts.index_update()
    out = [tuple(v.co) for v in bm.verts], [], [tuple(v.index for v in f.verts) for f in bm.faces]
    bm.free()
    return out


def test_meshes():
    return {
        "empty": make("empty", ([], [], [])),
        "quad": make("quad", grid(1, 1), 1),
        "cube": make("cube", CUBE, 1),
        "grid": make("grid", grid(4, 4)),
        "sheet": make("sheet", grid(5, 4, 0.2, 3), 3, 5),
        "ico": make("ico", ico(2, 0.06, 4), 2, 6),
        "ngons": make("ngons", ngons(), 3, 7),
        "odd": make("odd", odd(), 2, 8),
        "doubled": make("doubled", doubled(), 1, 9),
        "flat": make("flat", flat_cuts(), 1, 10),
        "tube": make("tube", tube(8, 3), 3, 11),
        "torus": make("torus", tube(8, 5, 0.05, True, 12), 2, 13),
        "rings": make("rings", rings(), 2, 14),
        "holed": make("holed", holed(), 2, 15),
        "monkey": make("monkey", monkey()),
    }


# Arguments: elements are sets of indices, written as in the fixture.


class Geom:
    """Elements of the input: {"v": indices, "e": ..., "f": ...}, "*" for all."""

    def __init__(self, **parts):
        self.parts = parts

    def resolve(self, bm):
        seqs = {"v": bm.verts, "e": bm.edges, "f": bm.faces}
        out = []
        for k in "vef":
            if k in self.parts:
                which = self.parts[k]
                out += seqs[k][:] if which == "*" else [seqs[k][i] for i in which]
        return out

    def dump(self):
        return {"geom": {k: v if v == "*" else list(v) for k, v in self.parts.items()}}


class One(Geom):
    """One element."""

    def resolve(self, bm):
        return super().resolve(bm)[0]

    def dump(self):
        return {"one": super().dump()["geom"]}


class Map:
    """Elements to values: [(kind, index, value)]; a value is a number or (kind, index)."""

    def __init__(self, items):
        self.items = items

    def resolve(self, bm):
        seqs = {"v": bm.verts, "e": bm.edges, "f": bm.faces}
        at = lambda x: seqs[x[0]][x[1]] if isinstance(x, tuple) else x
        return {seqs[k][i]: at(x) for k, i, x in self.items}

    def dump(self):
        return {"map": [[k + str(i), x[0] + str(x[1]) if isinstance(x, tuple) else x] for k, i, x in self.items]}


class SetOf(Geom):
    """A set of elements: a mapping without values."""

    def resolve(self, bm):
        return set(super().resolve(bm))

    def dump(self):
        return {"set": super().dump()["geom"]}


def resolve(x, bm):
    return x.resolve(bm) if isinstance(x, (Geom, Map)) else x


def dump_arg(x):
    if isinstance(x, (Geom, Map)):
        return x.dump()
    if isinstance(x, Matrix):
        return {"mat": [v for row in x for v in row]}
    if isinstance(x, (set, frozenset)):
        return {"flags": sorted(x)}
    if isinstance(x, Vector):
        return list(x)
    return x


def name_of(ele):
    kind = "v" if isinstance(ele, bmesh.types.BMVert) else "e" if isinstance(ele, bmesh.types.BMEdge) else "f"
    return "%s%d" % (kind, ele.index) if ele.is_valid else kind + "x"


def dump_slot(value):
    if isinstance(value, dict):
        return sorted([name_of(k), name_of(v) if hasattr(v, "is_valid") else v] for k, v in value.items())
    if isinstance(value, (list, tuple)):
        return " ".join(name_of(e) for e in value)
    return value


def state(bm, out):
    """Everything that can be seen of a mesh after an operator."""
    for seq in (bm.verts, bm.edges, bm.faces):
        seq.index_update()
    case = {"out": {k: dump_slot(v) for k, v in out.items()}}
    case["vn"] = floats([x for v in bm.verts for x in v.normal])
    case["fn"] = floats([x for f in bm.faces for x in f.normal])
    case["h"] = " ".join(name_of(e) for e in bm.select_history)
    me = bpy.data.meshes.new("out")
    bm.to_mesh(me)
    case["mesh"] = dump(me)
    bpy.data.meshes.remove(me)
    return case


def utils_call(bm, op, args):
    """The functions of `bmesh.utils` and of elements: single steps, for the structure itself."""
    ele = lambda x: One(**{x[0]: [int(x[1:])]}).resolve(bm) if isinstance(x, str) and x[1:].isdigit() else x
    loop = lambda f, i: bm.faces[f].loops[i]
    u = bmesh.utils
    a = {k: ele(v) for k, v in args.items()}
    if op == "edge_split":
        e, v = u.edge_split(a["e"], a["v"], a["fac"])
        return {"e": [e], "v": [v]}
    if op == "edge_rotate":
        e = u.edge_rotate(a["e"], a["ccw"])
        return {"e": [e] if e else []}
    if op == "face_split":
        f, l = u.face_split(a["f"], a["a"], a["b"], coords=a.get("coords", ()), use_exist=a.get("use_exist", True))
        return {"f": [f] if f else [], "e": [l.edge] if l else []}
    if op == "face_join":
        f = u.face_join([bm.faces[i] for i in args["faces"]], a.get("remove", True))
        return {"f": [f] if f else []}
    if op == "face_flip":
        u.face_flip(a["f"])
        return {}
    if op == "vert_collapse_edge":
        e = u.vert_collapse_edge(a["v"], a["e"])
        return {"e": [e] if e else []}
    if op == "vert_collapse_faces":
        e = u.vert_collapse_faces(a["v"], a["e"], a["fac"], a["join_faces"])
        return {"e": [e] if e else []}
    if op == "vert_dissolve":
        return {"ok": int(u.vert_dissolve(a["v"]))}
    if op == "vert_separate":
        return {"v": list(u.vert_separate(a["v"], [bm.edges[i] for i in args["edges"]]))}
    if op == "vert_splice":
        u.vert_splice(a["v"], a["into"])
        return {}
    if op == "loop_separate":
        v = u.loop_separate(loop(*args["loop"]))
        return {"v": [v] if v else []}
    if op == "face_vert_separate":
        v = u.face_vert_separate(a["f"], a["v"])
        return {"v": [v] if v else []}
    if op == "normal_update":
        bm.normal_update()
        return {}
    if op == "select_flush_mode":
        bm.select_mode = set(args["mode"])
        bm.select_flush_mode()
        return {}
    if op == "select_verts":
        for v in bm.verts:
            v.select = v.index in args["verts"]
        bm.select_flush(True)
        return {}
    if op == "hide":
        for e in a["geom"].resolve(bm):
            e.hide_set(True)
        return {}
    if op == "remove":
        seqs = {"v": bm.verts, "e": bm.edges, "f": bm.faces}
        for x, e in [(x, ele(x)) for x in args["order"]]:
            if e.is_valid:
                seqs[x[0]].remove(e)
        return {}
    raise KeyError(op)


JUNK = []


def run_once(me, op, args):
    bm = bmesh.new()
    bm.from_mesh(me)
    for seq in (bm.verts, bm.edges, bm.faces):
        seq.ensure_lookup_table()
    err = None
    out = {}
    try:
        if op.startswith("utils."):
            out = utils_call(bm, op[6:], args)
        else:
            out = getattr(bmesh.ops, op)(bm, **{k: resolve(v, bm) for k, v in args.items()}) or {}
    except (RuntimeError, ValueError) as ex:
        err = str(ex).strip()
    case = state(bm, out)
    if err is not None:
        case["err"] = err
    # Kept for a while, so the next run gets other addresses.
    JUNK.append(bm)
    if len(JUNK) > 7:
        JUNK.pop(random.randrange(len(JUNK))).free()
    return case


# Operators known to go through such a table: the few cases that come out the same a few times over need
# more tries.
# What depends on how the C library's `qsort` leaves equal values; left out of the small file, which has to
# come out the same everywhere.
SORTED = {("triangle_fill", "odd")}
HASHED = {"create_uvsphere", "extrude_edge_only", "extrude_face_region", "solidify", "spin", "subdivide_edgering"}


def shape_of(mesh):
    """A mesh without the order of its elements."""
    at = [struct.unpack("<3f", bytes.fromhex(mesh["v"][i : i + 24])) for i in range(0, len(mesh["v"]), 24)]
    at = [tuple(round(x, 4) for x in co) for co in at]
    edges = sorted(tuple(sorted((at[a], at[b]))) for a, b in zip(mesh["e"][::2], mesh["e"][1::2]))
    faces, start = [], 0
    for n in mesh["fs"]:
        faces.append(sorted(at[v] for v in mesh["cv"][start : start + n]))
        start += n
    return sorted(at), edges, sorted(faces)


def run_case(meshes, cases, op, mesh, args, most):
    results = [run_once(meshes[mesh], op, args) for _ in range(24 if op in HASHED else 4)]
    case = {"op": op, "in": mesh, "args": {k: dump_arg(v) for k, v in args.items()}}
    case.update(results[0])
    # Numbers may differ a little: sums over such a table.
    shape = lambda r: [r["out"], r["h"]] + [r["mesh"][k] for k in ("e", "fs", "cv", "ce")]
    # The sides come in the order of the table even where it happens to be the same every time.
    if op == "extrude_edge_only" or any(shape(r) != shape(results[0]) for r in results):
        case["u"] = 1
        first = shape_of(results[0]["mesh"])
        if any(shape_of(r["mesh"]) != first for r in results):
            print(op, "on", mesh, "gives different shapes: left out")
            return
    if len(json.dumps(case)) < most:
        cases.append(case)


def loop_cases(meshes):
    """The tools for loops of edges."""
    row, column, ring = list(range(12, 18)), [1, 7, 13, 19, 25], list(range(8, 16))
    chains = [
        ("sheet", row, False),
        ("sheet", column, False),
        ("grid", [10, 11, 12, 13, 14], False),
        ("tube", ring, True),
        ("torus", ring, True),
        ("torus", [3 + 8 * r for r in range(5)], True),
    ]
    frame = len(meshes["holed"].vertices) - 14
    chains.append(("holed", list(range(frame, frame + 14)), True))
    for m, verts, closed in chains:
        ends = {frozenset(p) for p in zip(verts, verts[1:] + verts[:1] if closed else verts[1:])}
        edges = [e.index for e in meshes[m].edges if frozenset(e.vertices) in ends]
        geom = Geom(e=edges)
        for how in ("CUBIC", "LINEAR"):
            yield "relax_edge_loops", m, {"geom": geom, "interpolation": how, "iterations": 1}
            yield "relax_edge_loops", m, {"geom": geom, "interpolation": how, "iterations": 5, "even_spacing": True}
            yield "space_edge_loops_evenly", m, {"geom": geom, "interpolation": how, "factor": 1.0}
            yield "space_edge_loops_evenly", m, {"geom": geom, "interpolation": how, "factor": 0.6, "lock_z": True}
            few = Geom(v=[verts[0], verts[2], verts[-1]])
            more = {"geom": few, "interpolation": how, "factor": 1.0}
            yield "curve_edge_loops_between_selected", m, more
            yield "curve_edge_loops_between_selected", m, {**more, "extend_loop": True, "regular": True}
            two = Geom(v=[verts[1], verts[3]])
            for clamp in ("RAISE", "LOWER"):
                clamped = {"clamp_elevation": clamp, "factor": 0.7, "lock_x": True}
                yield "curve_edge_loops_between_selected", m, {**more, "geom": two, "extend_loop": True, **clamped}
        yield "curve_edge_loops_between_selected", m, {"geom": Geom(v=verts), "factor": 1.0}
        for more in (
            {"regular": True},
            {"flatten": 1.0, "angle": 0.3},
            {"fit_method": 1, "factor": 0.5, "regular": True, "flatten": 0.4},
            {"custom_radius": 1.7, "lock_y": True, "flatten": 1.0},
        ):
            yield "circularize", m, {"geom": Geom(v=verts, e=edges), "factor": 1.0, **more}
    # Around faces, also up to a mirror plane.
    for m, faces in (("sheet", [6, 7, 11, 12]), ("grid", [5, 6, 9, 10, 8]), ("torus", [9, 10, 17, 18]), ("ico", range(9))):
        me = meshes[m]
        edges = sorted({me.loops[i].edge_index for f in faces for i in me.polygons[f].loop_indices})
        geom = Geom(v=sorted({v for f in faces for v in me.polygons[f].vertices}), e=edges, f=list(faces))
        for more in (
            {"regular": True, "flatten": 1.0},
            {"flatten": 0.0},
            {"regular": True, "flatten": 0.0, "fit_method": 1, "mirror_x": True, "mirror_y": True},
        ):
            yield "circularize", m, {"geom": geom, "factor": 1.0, **more}


def pick(rng, n, share):
    return [i for i in range(n) if rng.random() < share]


def all_cases(meshes):
    """(operator, mesh, arguments), in an order that doesn't change."""
    rng = random.Random(2026)
    every = list(meshes)
    solid = [m for m in every if m not in ("empty", "monkey", "rings", "holed")]
    small = ["quad", "cube", "ngons", "odd", "tube"]
    rich = ["sheet", "ngons", "odd", "doubled", "torus"]
    size = {m: (len(me.vertices), len(me.edges), len(me.polygons)) for m, me in meshes.items()}
    tilt = Matrix.Rotation(0.4, 4, Vector((1, 2, 3))) @ Matrix.Translation((0.3, -0.2, 0.5))

    def some(m, k, share=0.4):
        n = size[m]["vef".index(k)]
        return Geom(**{k: pick(rng, n, share)})

    def region(m, share=0.35):
        """Some faces with their edges and vertices."""
        me = meshes[m]
        faces = pick(rng, size[m][2], share)
        edges = sorted({me.loops[i].edge_index for f in faces for i in me.polygons[f].loop_indices})
        verts = sorted({v for f in faces for v in me.polygons[f].vertices})
        return Geom(v=verts, e=edges, f=faces)

    for m in every:
        yield "utils.normal_update", m, {}

    # Single steps.
    for m in solid:
        nv, ne, nf = size[m]
        me = meshes[m]
        for _ in range(2):
            e = rng.randrange(ne)
            v = me.edges[e].vertices[rng.randrange(2)]
            yield "utils.edge_split", m, {"e": "e%d" % e, "v": "v%d" % v, "fac": 0.3}
            yield "utils.vert_collapse_edge", m, {"e": "e%d" % e, "v": "v%d" % v}
            yield "utils.vert_collapse_faces", m, {"e": "e%d" % e, "v": "v%d" % v, "fac": 0.25, "join_faces": True}
            yield "utils.edge_rotate", m, {"e": "e%d" % rng.randrange(ne), "ccw": rng.random() < 0.5}
            yield "utils.vert_dissolve", m, {"v": "v%d" % rng.randrange(nv)}
            yield "utils.face_flip", m, {"f": "f%d" % rng.randrange(nf)}
            f = me.polygons[rng.randrange(nf)]
            yield "utils.face_vert_separate", m, {"f": "f%d" % f.index, "v": "v%d" % rng.choice(f.vertices[:])}
            yield "utils.loop_separate", m, {"loop": [f.index, rng.randrange(f.loop_total)]}
            if f.loop_total > 3:
                i = rng.randrange(f.loop_total)
                a, b = f.vertices[i], f.vertices[(i + 2) % f.loop_total]
                yield "utils.face_split", m, {"f": "f%d" % f.index, "a": "v%d" % a, "b": "v%d" % b}
                yield (
                    "utils.face_split",
                    m,
                    {"f": "f%d" % f.index, "a": "v%d" % a, "b": "v%d" % b, "coords": [[0.5, 0.5, 0.5], [0.7, 0.7, 0.2]]},
                )
            v = rng.randrange(nv)
            around = [e.index for e in me.edges if v in e.vertices[:]]
            yield "utils.vert_separate", m, {"v": "v%d" % v, "edges": around[: len(around) // 2 + 1]}
            a, b = rng.sample(range(nv), 2)
            yield "utils.vert_splice", m, {"v": "v%d" % a, "into": "v%d" % b}
            yield "utils.select_verts", m, {"verts": pick(rng, nv, 0.5)}
        corner = {}
        for p in me.polygons:
            for i in p.loop_indices:
                corner.setdefault(me.loops[i].edge_index, []).append(p.index)
        pairs = [fs for fs in corner.values() if len(fs) == 2 and fs[0] != fs[1]]
        for fs in rng.sample(pairs, min(2, len(pairs))):
            yield "utils.face_join", m, {"faces": fs}
        order = ["v%d" % i for i in pick(rng, nv, 0.1)]
        order += ["e%d" % i for i in pick(rng, ne, 0.1)] + ["f%d" % i for i in pick(rng, nf, 0.2)]
        rng.shuffle(order)
        yield "utils.remove", m, {"order": order}
        for mode in ("VERT", "EDGE", "FACE"):
            yield "utils.select_flush_mode", m, {"mode": [mode]}

    # Making meshes.
    for m in ("empty", "sheet"):
        for uvs in (False, True):
            more = {"calc_uvs": uvs}
            yield "create_grid", m, {"x_segments": 3, "y_segments": 2, "size": 1.5, "matrix": tilt, **more}
            yield "create_uvsphere", m, {"u_segments": 8, "v_segments": 5, "radius": 1.2, "matrix": tilt, **more}
            yield "create_icosphere", m, {"subdivisions": 1, "radius": 0.8, "matrix": tilt, **more}
            yield "create_icosphere", m, {"subdivisions": 3, "radius": 0.8, "matrix": tilt, **more}
            yield "create_monkey", m, {"matrix": tilt, **more}
            yield "create_cube", m, {"size": 2.5, "matrix": tilt, **more}
            yield "create_quadsphere", m, {"segments": 4, "radius": 1.0, "method": "EVEN_AREA", **more}
            yield "create_quadsphere", m, {"segments": 5, "radius": 1.0, "method": "EVEN_ANGLE", "matrix": tilt, **more}
            for caps, tris in ((False, False), (True, False), (True, True)):
                cap = {"cap_ends": caps, "cap_tris": tris, **more}
                yield "create_circle", m, {"segments": 7, "radius": 1.1, "matrix": tilt, **cap}
                yield "create_cone", m, {"segments": 6, "radius1": 1.0, "radius2": 0.4, "depth": 2.0, **cap}
                yield "create_cone", m, {"segments": 5, "radius1": 1.0, "radius2": 0.0, "depth": 2.0, "matrix": tilt, **cap}
                yield "create_cone", m, {"segments": 5, "radius1": 0.0, "radius2": 1.0, "depth": 1.0, **cap}
        yield "create_vert", m, {"co": (1.0, 2.0, 3.0)}

    # Moving vertices.
    for m in ("sheet", "odd"):
        yield "transform", m, {"matrix": tilt, "verts": some(m, "v", 0.7)}
        yield "transform", m, {"matrix": tilt, "space": tilt, "verts": some(m, "v", 0.7)}
        yield "translate", m, {"vec": (0.1, 0.2, -0.3), "space": tilt, "verts": some(m, "v", 0.7)}
        yield "rotate", m, {"cent": (1, 1, 1), "matrix": Matrix.Rotation(0.7, 3, "Y"), "verts": some(m, "v", 0.7)}
        yield "scale", m, {"vec": (2.0, 0.5, -1.0), "space": tilt, "verts": some(m, "v", 0.7)}
        yield "smooth_vert", m, {"verts": some(m, "v", 0.8), "factor": 0.5, "use_axis_x": True, "use_axis_z": True}
        yield (
            "smooth_vert",
            m,
            {
                "verts": Geom(v="*"), "factor": 0.8, "mirror_clip_x": True, "clip_dist": 0.3,
                "use_axis_x": True, "use_axis_y": True, "use_axis_z": True,
            },
        )

    # Extruding.
    for m in solid:
        yield "extrude_discrete_faces", m, {"faces": some(m, "f")}
        yield "extrude_edge_only", m, {"edges": some(m, "e", 0.3)}
        yield "extrude_vert_indiv", m, {"verts": some(m, "v", 0.3)}
        yield "extrude_face_region", m, {"geom": region(m)}
        yield "extrude_face_region", m, {"geom": region(m), "use_keep_orig": True}
        yield "extrude_face_region", m, {"geom": region(m, 0.6), "use_dissolve_ortho_edges": True}
        yield "solidify", m, {"geom": region(m, 0.8), "thickness": 0.1}
    for m in ("sheet", "cube"):
        yield "extrude_discrete_faces", m, {"faces": some(m, "f"), "use_normal_flip": True}
        yield "extrude_edge_only", m, {"edges": some(m, "e", 0.3), "use_normal_flip": True}
        yield "extrude_face_region", m, {"geom": region(m), "use_normal_flip": True, "skip_input_flip": True}
        yield "extrude_face_region", m, {"geom": region(m), "use_normal_from_adjacent": True}
        yield "extrude_face_region", m, {"geom": region(m), "edges_exclude": SetOf(**some(m, "e", 0.2).parts)}
        yield "extrude_face_region", m, {"geom": Geom(v="*", e="*", f="*")}

    # Copies.
    for m in solid:
        yield "duplicate", m, {"geom": region(m)}
        yield "split", m, {"geom": region(m)}
        yield "delete", m, {"geom": some(m, "v", 0.2), "context": "VERTS"}
        yield "delete", m, {"geom": some(m, "e", 0.2), "context": "EDGES"}
        yield "delete", m, {"geom": region(m), "context": "FACES_ONLY"}
        yield "delete", m, {"geom": region(m), "context": "EDGES_FACES"}
        yield "delete", m, {"geom": region(m), "context": "FACES"}
        yield "delete", m, {"geom": region(m), "context": "FACES_KEEP_BOUNDARY"}
        yield "delete", m, {"geom": region(m), "context": "TAGGED_ONLY"}
    yield "duplicate", "sheet", {"geom": Geom(v="*", e="*", f="*"), "use_edge_flip_from_face": True}
    yield "split", "odd", {"geom": region("odd", 0.7), "use_only_faces": True}
    for m in ("quad", "sheet", "odd"):
        turn = {"cent": (-1, 0, 0), "axis": (0, 1, 0), "dvec": (0, 0.05, 0), "steps": 3}
        yield "spin", m, {"geom": region(m, 0.5), "angle": 1.5, **turn}
        yield "spin", m, {"geom": region(m, 0.5), "angle": 1.5, "use_duplicate": True, **turn}
        yield "spin", m, {"geom": region(m, 0.5), "angle": 1.5, "use_normal_flip": True, "space": tilt, **turn}
        turn["dvec"] = (0, 0, 0)
        turn["steps"] = 5
        yield "spin", m, {"geom": region(m, 0.5), "angle": 2 * math.pi, "use_merge": True, **turn}
    for m in ("cube", "sheet", "odd", "ngons"):
        for axis in "XYZ":
            yield "mirror", m, {"geom": Geom(v="*", e="*", f="*"), "axis": axis, "merge_dist": 0.15}
        yield (
            "mirror",
            m,
            {"geom": region(m), "matrix": tilt, "axis": "X", "mirror_u": True, "mirror_v": True, "mirror_udim": True},
        )

    # Merging.
    for m in solid:
        for dist in (0.001, 0.7, 1.2):
            yield "remove_doubles", m, {"verts": Geom(v="*"), "dist": dist}
        yield "remove_doubles", m, {"verts": some(m, "v", 0.6), "dist": 1.1, "use_connected": True}
        yield "find_doubles", m, {"verts": some(m, "v", 0.7), "keep_verts": some(m, "v", 0.2), "dist": 1.2}
        yield "collapse", m, {"edges": some(m, "e", 0.2)}
        yield "collapse", m, {"edges": some(m, "e", 0.2), "uvs": True}
        yield "collapse_uvs", m, {"edges": some(m, "e", 0.2)}
        verts = pick(rng, size[m][0], 0.3) or [0]
        yield "pointmerge", m, {"verts": Geom(v=verts), "merge_co": (0.5, 0.4, 0.3)}
        yield "pointmerge", m, {"verts": Geom(v=verts), "merge_co": (0.5, 0.4, 0.3), "vert_target": One(v=[verts[-1]])}
        yield "pointmerge_facedata", m, {"verts": Geom(v=verts), "vert_target": One(v=[verts[0]])}
        yield "average_vert_facedata", m, {"verts": Geom(v=verts)}
        ids = list(range(size[m][0]))
        rng.shuffle(ids)
        half = len(ids) // 2
        pairs = [("v", v, ("v", rng.choice(ids[half:]))) for v in ids[: max(1, half // 2)]]
        yield "weld_verts", m, {"targetmap": Map(pairs)}
        yield "weld_verts", m, {"targetmap": Map(pairs), "use_centroid": True}
        yield "weld_verts", m, {"targetmap": Map(pairs), "average_vert_data": True}

    # Dissolving.
    for m in solid:
        yield "dissolve_faces", m, {"faces": some(m, "f", 0.5)}
        yield "dissolve_faces", m, {"faces": some(m, "f", 0.8), "use_verts": True}
        yield "dissolve_edges", m, {"edges": some(m, "e", 0.3)}
        yield "dissolve_edges", m, {"edges": some(m, "e", 0.3), "use_verts": True, "angle_threshold": math.pi}
        yield "dissolve_edges", m, {"edges": some(m, "e", 0.3), "use_verts": True, "use_face_split": True, "angle_threshold": 0.5}
        yield (
            "dissolve_edges",
            m,
            {"edges": some(m, "e", 0.3), "use_verts": True, "use_preserve_quads": True, "angle_threshold": 1.0},
        )
        yield "dissolve_verts", m, {"verts": some(m, "v", 0.25)}
        yield "dissolve_verts", m, {"verts": some(m, "v", 0.25), "use_face_split": True}
        yield "dissolve_verts", m, {"verts": some(m, "v", 0.25), "use_boundary_tear": True}
        every_ve = {"verts": Geom(v="*"), "edges": Geom(e="*")}
        yield "dissolve_limit", m, {"angle_limit": 0.1, **every_ve}
        yield "dissolve_limit", m, {"angle_limit": 0.6, "use_dissolve_boundaries": True, **every_ve}
        yield "dissolve_limit", m, {"angle_limit": 0.6, "delimit": {"MATERIAL", "SEAM"}, **every_ve}
        yield "dissolve_limit", m, {"angle_limit": 0.9, "delimit": {"SHARP", "UV", "NORMAL"}, **every_ve}
        yield "dissolve_degenerate", m, {"dist": 0.001, "edges": Geom(e="*")}
        yield "dissolve_degenerate", m, {"dist": 0.8, "edges": some(m, "e", 0.6)}

    # Faces.
    for m in solid + ["monkey"]:
        for quad, ngon in (
            ("BEAUTY", "BEAUTY"), ("FIXED", "EAR_CLIP"), ("ALTERNATE", "BEAUTY"), ("SHORT_EDGE", "EAR_CLIP"), ("LONG_EDGE", "BEAUTY"),
        ):
            if m == "monkey" and quad != "BEAUTY":
                continue
            yield "triangulate", m, {"faces": Geom(f="*"), "quad_method": quad, "ngon_method": ngon}
        yield "recalc_face_normals", m, {"faces": Geom(f="*")}
        if m == "monkey":
            continue
        yield "recalc_face_normals", m, {"faces": some(m, "f", 0.6)}
        yield "reverse_faces", m, {"faces": some(m, "f")}
        yield "flip_quad_tessellation", m, {"faces": some(m, "f")}
        for contract in (False, True):
            for use_faces in (False, True):
                yield (
                    "region_extend",
                    m,
                    {"geom": region(m), "use_contract": contract, "use_faces": use_faces, "use_face_step": contract},
                )
        yield "rotate_uvs", m, {"faces": some(m, "f"), "use_ccw": rng.random() < 0.5}
        yield "reverse_uvs", m, {"faces": some(m, "f")}
    for m in ("sheet", "odd"):
        for index in (0, 1):
            yield "rotate_colors", m, {"faces": some(m, "f"), "use_ccw": index == 0, "color_index": index}
            yield "reverse_colors", m, {"faces": some(m, "f"), "color_index": index}

    # Subdividing.
    for m in solid:
        for corner in ("STRAIGHT_CUT", "INNER_VERT", "PATH", "FAN"):
            yield (
                "subdivide_edges",
                m,
                {"edges": some(m, "e", 0.5), "cuts": rng.randrange(1, 4), "quad_corner_type": corner, "use_grid_fill": True},
            )
        yield "subdivide_edges", m, {"edges": Geom(e="*"), "cuts": 2, "use_grid_fill": True, "smooth": 0.8, "smooth_falloff": "LINEAR"}
        yield "bisect_edges", m, {"edges": some(m, "e", 0.4), "cuts": 2}
    for m in ("cube", "torus", "ico"):
        edges = {"edges": Geom(e="*"), "cuts": 3, "use_grid_fill": True}
        yield "subdivide_edges", m, {**edges, "smooth": 1.0, "smooth_falloff": "SMOOTH", "use_smooth_even": True}
        yield "subdivide_edges", m, {**edges, "smooth": 1.0, "use_sphere": True}
        yield "subdivide_edges", m, {**edges, "fractal": 0.5, "along_normal": 0.3, "seed": 5}
        yield "subdivide_edges", m, {"edges": some(m, "e", 0.3), "cuts": 2, "use_single_edge": True, "use_grid_fill": True}
        yield "subdivide_edges", m, {"edges": some(m, "e", 0.5), "cuts": 1, "use_only_quads": True}
        cut = pick(rng, size[m][1], 0.4)
        percents = Map([("e", e, round(rng.random(), 3)) for e in cut])
        yield "subdivide_edges", m, {"edges": Geom(e=cut), "cuts": 1, "edge_percents": percents, "use_grid_fill": True}
        yield "bisect_edges", m, {"edges": Geom(e=cut), "cuts": 1, "edge_percents": percents}


def more_cases(meshes):
    """The other operators, in a list of their own so that the ones above stay as they are."""
    rng = random.Random(2027)
    solid = [m for m in meshes if m not in ("empty", "monkey")]
    size = {m: (len(me.vertices), len(me.edges), len(me.polygons)) for m, me in meshes.items()}

    def some(m, k, share=0.4):
        return Geom(**{k: pick(rng, size[m]["vef".index(k)], share)})

    def open_edges(m, test=lambda co: True):
        """Edges with one face or none whose middle passes a test."""
        me = meshes[m]
        used = [0] * len(me.edges)
        for c in me.loops:
            used[c.edge_index] += 1
        co = lambda e: sum((me.vertices[v].co for v in e.vertices), Vector()) / 2
        return [e.index for e in me.edges if used[e.index] < 2 and test(co(e))]

    every = Geom(v="*", e="*", f="*")
    for m in solid:
        for more in (
            {"use_even_offset": True},
            {"use_even_offset": True, "depth": 0.2, "use_relative_offset": True, "use_interpolate": True},
            {"depth": -0.1, "use_interpolate": True},
        ):
            yield "inset_individual", m, {"faces": some(m, "f", 0.6), "thickness": 0.12, **more}
        for more in (
            {"use_boundary": True, "use_even_offset": True},
            {"use_boundary": True, "use_even_offset": True, "use_interpolate": True, "depth": 0.15},
            {"use_outset": True, "use_relative_offset": True, "depth": 0.1},
            {"use_boundary": True, "use_even_offset": True, "use_edge_rail": True, "use_relative_offset": True, "depth": 0.1},
        ):
            yield "inset_region", m, {"faces": some(m, "f", 0.5), "thickness": 0.1, **more}
        for mode in ("MEAN_WEIGHTED", "MEAN", "BOUNDS"):
            relative = mode == "BOUNDS"
            yield "poke", m, {"faces": some(m, "f"), "offset": 0.2, "center_mode": mode, "use_relative_offset": relative}
        yield "split_edges", m, {"edges": some(m, "e", 0.5)}
        yield "split_edges", m, {"edges": some(m, "e", 0.6), "verts": some(m, "v", 0.4), "use_verts": True}
        yield "rotate_edges", m, {"edges": some(m, "e", 0.15), "use_ccw": True}
        yield "rotate_edges", m, {"edges": some(m, "e", 0.6)}
        yield "connect_verts", m, {"verts": some(m, "v", 0.3), "check_degenerate": True}
        yield "connect_verts", m, {"verts": some(m, "v", 0.4), "faces_exclude": some(m, "f", 0.2)}
        yield "connect_verts_concave", m, {"faces": Geom(f="*")}
        yield "connect_verts_nonplanar", m, {"faces": Geom(f="*"), "angle_limit": 0.1}
        for _ in range(3):
            pair = rng.sample(range(size[m][0]), 2)
            yield "connect_vert_pair", m, {"verts": Geom(v=pair)}
        yield "planar_faces", m, {"faces": Geom(f="*"), "iterations": 5, "factor": 0.5}
        for method in (0, 1, 2):
            lock = {"lock_z": True} if method == 1 else {}
            turned = {"view_normal": Vector((1, 2, 2)).normalized()} if method == 2 else {}
            yield "flatten", m, {"geom": Geom(e=some(m, "e", 0.2).parts["e"], f=some(m, "f").parts["f"]), "factor": 0.8, "method": method, **lock, **turned}
        for more in ({}, {"clear_outer": True}, {"clear_inner": True, "use_snap_center": True, "dist": 0.1}):
            plane = {"plane_co": (0.6, 0.45, 0.1), "plane_no": (0.6, 0.64, 0.48)}
            yield "bisect_plane", m, {"geom": every, **plane, **more}
            plane = {"plane_co": (1.0, 0.0, 0.0), "plane_no": (1.0, 0.0, 0.0), "dist": 0.0001}
            yield "bisect_plane", m, {"geom": every, **plane, **more}
        for direction in ("-X", "Y", "Z"):
            yield "symmetrize", m, {"input": every, "direction": direction, "dist": 0.001}
        yield "wireframe", m, {"faces": Geom(f="*"), "thickness": 0.1, "use_boundary": True, "use_even_offset": True}
        yield (
            "wireframe",
            m,
            {
                "faces": some(m, "f", 0.6), "thickness": 0.15, "offset": 0.4, "use_replace": True, "use_boundary": True,
                "use_crease": True, "crease_weight": 0.7, "use_relative_offset": True,
            },
        )
        yield "wireframe", m, {"faces": some(m, "f", 0.6), "thickness": 0.1, "use_even_offset": True}
        yield "beautify_fill", m, {"faces": Geom(f="*"), "edges": Geom(e="*"), "method": "AREA"}
        yield "beautify_fill", m, {"faces": Geom(f="*"), "edges": Geom(e="*"), "method": "ANGLE"}
        for more in (
            {"angle_face_threshold": 1.0, "angle_shape_threshold": 1.2},
            {"angle_face_threshold": math.pi, "angle_shape_threshold": math.pi, "topology_influence": 1.2},
            {"angle_face_threshold": math.pi, "angle_shape_threshold": math.pi, "cmp_seam": True, "cmp_sharp": True},
            {"angle_face_threshold": math.pi, "angle_shape_threshold": math.pi, "cmp_uvs": True, "cmp_materials": True},
        ):
            yield "join_triangles", m, {"faces": Geom(f="*"), **more}
        yield "face_attribute_fill", m, {"faces": some(m, "f", 0.3), "use_normals": True, "use_data": True}
        yield "holes_fill", m, {"edges": Geom(e=open_edges(m)), "sides": 0}
        yield "holes_fill", m, {"edges": Geom(e=open_edges(m)), "sides": 4}
        yield "edgenet_prepare", m, {"edges": some(m, "e", 0.1)}
        yield "edgenet_fill", m, {"edges": Geom(e=open_edges(m)), "mat_nr": 1, "use_smooth": True}
        yield "contextual_create", m, {"geom": some(m, "v", 0.15)}
        yield "contextual_create", m, {"geom": some(m, "f", 0.5)}
        yield "triangle_fill", m, {"edges": Geom(e=open_edges(m)), "use_beauty": True}
        yield "triangle_fill", m, {"edges": Geom(e=open_edges(m)), "use_dissolve": True, "normal": (0, 0, 1)}
        yield "offset_edgeloops", m, {"edges": some(m, "e", 0.15)}
        yield "offset_edgeloops", m, {"edges": some(m, "e", 0.1), "use_cap_endpoint": True}
        yield "unsubdivide", m, {"verts": Geom(v="*"), "iterations": 1}
        yield "unsubdivide", m, {"verts": Geom(v="*"), "iterations": 3}
        yield "bridge_loops", m, {"edges": Geom(e=open_edges(m))}
        yield "subdivide_edgering", m, {"edges": some(m, "e", 0.3), "cuts": 2, "interp_mode": "LINEAR"}

    # Chosen edges of the meshes made for it.
    gap = lambda z: lambda co: co.x < 3.0 and (0.3 < co.z < 1.9 if z == 0 else 1.9 < co.z < 3.3)
    two = Geom(e=open_edges("rings", gap(0)))
    uneven = Geom(e=open_edges("rings", gap(1)))
    strips = Geom(e=open_edges("rings", lambda co: co.x > 3.0))
    most = Geom(e=open_edges("rings", lambda co: co.x < 3.0 and 0.3 < co.z < 3.3))
    for edges in (two, uneven, strips, most):
        yield "bridge_loops", "rings", {"edges": edges}
        yield "bridge_loops", "rings", {"edges": edges, "twist_offset": 2}
        yield "bridge_loops", "rings", {"edges": edges, "use_merge": True, "merge_factor": 0.3}
        yield "bridge_loops", "rings", {"edges": edges, "use_cyclic": True}
        yield "bridge_loops", "rings", {"edges": edges, "use_pairs": True}
        yield "edgeloop_fill", "rings", {"edges": edges, "mat_nr": 2, "use_smooth": True}
        yield "edgenet_prepare", "rings", {"edges": edges}
        yield "contextual_create", "rings", {"geom": Geom(e=edges.parts["e"])}
    frame = open_edges("holed", lambda co: co.x > 7.5)
    for edges in ([0, 1, 2, 3], [1, 2]):
        opposite = [7, 8, 9, 10] if len(edges) == 4 else [8, 9]
        for simple in (False, True):
            ends = Geom(e=[frame[i] for i in edges + opposite])
            yield "grid_fill", "holed", {"edges": ends, "use_interp_simple": simple, "mat_nr": 1, "use_smooth": True}
    yield "edgeloop_fill", "holed", {"edges": Geom(e=frame)}
    side = open_edges("holed", lambda co: co.x < 6.5 and (co.y < 0.3 or co.y > 5.7))
    yield "grid_fill", "holed", {"edges": Geom(e=side)}
    yield "bridge_loops", "holed", {"edges": Geom(e=side)}
    for m, share in (("tube", 2), ("torus", 3), ("sheet", 2), ("grid", 2)):
        me = meshes[m]
        for _ in range(2):
            # The ring an edge is in.
            ring, stack = set(), [rng.randrange(size[m][1])]
            while stack:
                e = stack.pop()
                if e in ring:
                    continue
                ring.add(e)
                for p in me.polygons:
                    around = [me.loops[i].edge_index for i in p.loop_indices]
                    if e in around and len(around) == 4:
                        stack.append(around[(around.index(e) + 2) % 4])
            for mode in ("LINEAR", "PATH", "SURFACE"):
                cut = {"edges": Geom(e=sorted(ring)), "cuts": share, "interp_mode": mode, "smooth": 1.0}
                yield "subdivide_edgering", m, cut
                yield "subdivide_edgering", m, {**cut, "profile_shape": "SPHERE", "profile_shape_factor": 0.3}
            yield "offset_edgeloops", m, {"edges": Geom(e=sorted(ring))}


def bevel_cases(meshes):
    rng = random.Random(2028)
    size = {m: (len(me.vertices), len(me.edges), len(me.polygons)) for m, me in meshes.items()}
    every = Geom(v="*", e="*")
    # Python leaves every slot at zero that isn't given.
    base = {"offset": 0.12, "segments": 1, "profile": 0.5, "affect": "EDGES", "material": -1, "spread": 0.1}

    def some(m, share):
        return Geom(e=pick(rng, size[m][1], share))

    solid = [m for m in meshes if m not in ("empty", "monkey", "holed", "rings")]
    for m in solid:
        for segments in (1, 2, 3):
            yield "bevel", m, {**base, "geom": Geom(e="*"), "segments": segments, "offset": 0.08}
            yield "bevel", m, {**base, "geom": some(m, 0.3), "segments": segments, "loop_slide": segments != 2}
            yield "bevel", m, {**base, "geom": Geom(v="*"), "segments": segments, "affect": "VERTICES"}
        yield "bevel", m, {**base, "geom": some(m, 0.5), "segments": 4, "offset": 0.9, "clamp_overlap": True}
        yield "bevel", m, {**base, "geom": some(m, 0.15), "segments": 2, "mark_seam": True, "mark_sharp": True}
    for m in ("cube", "sheet", "ico", "tube", "ngons"):
        for kind, offset in (("WIDTH", 0.1), ("DEPTH", 0.05), ("PERCENT", 20.0), ("ABSOLUTE", 0.15)):
            for affect in ("EDGES", "VERTICES"):
                geom = every if affect == "VERTICES" else some(m, 0.6)
                yield "bevel", m, {**base, "geom": geom, "offset": offset, "offset_type": kind, "affect": affect, "segments": 2}
        for profile in (0.0, 0.15, 0.25, 0.7, 1.0):
            for segments in (2, 3, 5):
                yield "bevel", m, {**base, "geom": some(m, 0.7), "profile": profile, "segments": segments}
        for outer, inner in (("PATCH", "SHARP"), ("ARC", "ARC"), ("SHARP", "ARC")):
            for segments in (1, 2, 3):
                miter = {"miter_outer": outer, "miter_inner": inner, "segments": segments}
                yield "bevel", m, {**base, "geom": some(m, 0.4), **miter}
        yield "bevel", m, {**base, "geom": some(m, 0.8), "segments": 3, "vmesh_method": "CUTOFF"}
        for mode in ("NEW", "AFFECTED", "ALL"):
            yield "bevel", m, {**base, "geom": some(m, 0.3), "face_strength_mode": mode, "material": 2}
    yield "bevel", "monkey", {**base, "geom": some("monkey", 0.1), "offset": 0.02, "segments": 3}
    yield "bevel", "monkey", {**base, "geom": Geom(e="*"), "offset": 0.01, "segments": 2, "clamp_overlap": True}


def reference_ops(path, only, every=1, most=1e9):
    meshes = test_meshes()
    cases = []
    chosen = [*all_cases(meshes), *more_cases(meshes), *bevel_cases(meshes), *loop_cases(meshes)]
    total = {}
    for op, _, _ in chosen:
        total[op] = total.get(op, 0) + 1
    seen = {}
    for op, mesh, args in chosen:
        seen[op] = seen.get(op, -1) + 1
        if only and op not in only or every > 1 and total[op] > 6 and seen[op] % every:
            continue
        if every > 1 and (op, mesh) in SORTED:
            continue
        run_case(meshes, cases, op, mesh, args, most)
    doc = {"meshes": {k: dump(me) for k, me in meshes.items()}, "cases": cases}
    with gzip.GzipFile(path, "wb", 9, mtime=0) as f:
        f.write(json.dumps(doc, separators=(",", ":")).encode())
    unstable = sorted({c["op"] for c in cases if "u" in c})
    print(len(cases), "cases, different from run to run:", *unstable)


def reference_times(path, sizes):
    """The best of three for each step, in seconds. Over a million vertices once, and only what fits memory."""
    out = {}
    for verts in sizes:
        n = round(math.sqrt(verts)) - 1
        row = {}
        me = make("big", grid(n, n, 0.1, 1))

        def best(name, work, setup=lambda: None, after=lambda x: None):
            times = []
            for _ in range(1 if verts > 1_000_000 else 3):
                arg = setup()
                t = time.perf_counter()
                got = work(arg)
                times.append(time.perf_counter() - t)
                after(arg if got is None else got)
            row[name] = min(times)

        def loaded(_=None):
            bm = bmesh.new()
            bm.from_mesh(me)
            return bm

        def op(name, pick_elems, **args):
            def work(bm):
                getattr(bmesh.ops, name)(bm, **pick_elems(bm), **args)

            best(name, work, loaded, lambda bm: bm.free())

        best("from_mesh", loaded, after=lambda bm: bm.free())
        target = bpy.data.meshes.new("target")
        best("to_mesh", lambda bm: bm.to_mesh(target), loaded, lambda bm: bm.free())
        best("copy", lambda bm: bm.copy(), loaded, lambda bm: bm.free())
        best("normal_update", lambda bm: bm.normal_update(), loaded, lambda bm: bm.free())
        every = lambda bm: {"geom": bm.verts[:] + bm.edges[:] + bm.faces[:]}
        op("triangulate", lambda bm: {"faces": bm.faces[:]})
        op("remove_doubles", lambda bm: {"verts": bm.verts[:]}, dist=0.0001)
        op("recalc_face_normals", lambda bm: {"faces": bm.faces[:]})
        if verts > 1_000_000:
            out[str(len(me.vertices))] = row
            print(verts, row)
            continue
        op("duplicate", every)
        op("extrude_face_region", every)
        op("dissolve_limit", lambda bm: {"verts": bm.verts[:], "edges": bm.edges[:]}, angle_limit=0.1)
        op("subdivide_edges", lambda bm: {"edges": bm.edges[:]}, cuts=1, use_grid_fill=True)
        op("inset_individual", lambda bm: {"faces": bm.faces[:]}, thickness=0.1)
        bevel = {"offset": 0.1, "segments": 1, "profile": 0.5, "affect": "EDGES", "material": -1}
        op("bevel", lambda bm: {"geom": bm.edges[:]}, **bevel)
        out[str(len(me.vertices))] = row
        bpy.data.meshes.remove(me)
        bpy.data.meshes.remove(target)
        print(verts, row)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)


def main():
    args = sys.argv[sys.argv.index("--") + 1 :]
    if args[0] == "ops":
        reference_ops(args[1], set(args[2].split(",")) if len(args) > 2 else None)
    elif args[0] == "some":
        reference_ops(args[1], None, 4, 60_000)
    elif args[0] == "times":
        reference_times(args[1], [int(a) for a in args[2:]] or [100_000])
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
