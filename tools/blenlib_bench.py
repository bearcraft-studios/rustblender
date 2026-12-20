# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Blender's side of `base_bench` (crates/blenkernel/examples/base_bench.rs).

    blender -b --factory-startup [-t 1] --python blenlib_bench.py -- FILE.blend [RUNS] [OUT_DIR]

Prints medians in milliseconds. Every run opens the file again, so nothing Blender keeps from the last
one helps it. Queries go through Python one by one, so their time includes the calls: the line "calls"
is what as many empty calls take.
"""

import array
import sys
import time

import bpy
from mathutils import Vector, bvhtree, kdtree

argv = sys.argv[sys.argv.index("--") + 1:]
path, runs = argv[0], int(argv[1]) if len(argv) > 1 else 5
out_dir = argv[2] if len(argv) > 2 else None
times = {}


def timed(name, f):
    t = time.perf_counter()
    r = f()
    times.setdefault(name, []).append((time.perf_counter() - t) * 1e3)
    return r


def meshes():
    return [me for me in bpy.data.meshes if me.polygons]


def both():
    for me in meshes():
        me.calc_loop_triangles()
        me.vertex_normals[0].vector


for _ in range(runs):
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    timed("normals + triangles", both)
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    timed("face normals", lambda: [me.polygon_normals[0].vector for me in meshes()])
    timed("vertex normals, face normals ready", lambda: [me.vertex_normals[0].vector for me in meshes()])
    timed("triangles, face normals ready", lambda: [me.calc_loop_triangles() for me in meshes()])

big = max(meshes(), key=lambda me: len(me.polygons))
if out_dir:
    for items, prop, kind, name in [(big.polygon_normals, "vector", "f", "face_normals"),
                                    (big.vertex_normals, "vector", "f", "vert_normals"),
                                    (big.loop_triangles, "loops", "i", "corner_tris")]:
        a = array.array(kind, [0]) * (len(items) * 3)
        items.foreach_get(prop, a)
        with open(f"{out_dir}/{name}.original", "wb") as f:
            a.tofile(f)

state = 9


def point():
    global state
    p = []
    for _ in range(3):
        state = (state * 1664525 + 1013904223) & 0xFFFFFFFF
        p.append(((state >> 8) % (1 << 20)) / (1 << 20))
    return Vector(p)


ob = next(o for o in bpy.data.objects if o.data == big)
dg = bpy.context.evaluated_depsgraph_get()
for _ in range(min(runs, 3)):
    tree = timed("BVH tree of the biggest mesh", lambda: bvhtree.BVHTree.FromObject(ob, dg))
co = [c for c in ob.bound_box]
lo, hi = Vector([min(c[k] for c in co) for k in range(3)]), Vector([max(c[k] for c in co) for k in range(3)])
size = hi - lo
queries = [(lo + size * point(), lo + size * point()) for _ in range(100000)]
rays = [(a, (b - a).normalized()) for a, b in queries]


class Nothing:
    def call(self, a, b):
        pass


nothing = Nothing().call
for _ in range(runs):
    timed("100,000 rays", lambda: [tree.ray_cast(a, d) for a, d in rays])
    timed("100,000 nearest points", lambda: [tree.find_nearest(a) for a, _ in rays])
    timed("calls", lambda: [nothing(a, d) for a, d in rays])

state = 5
points = [point() for _ in range(1000000)]
for _ in range(runs):
    kd = kdtree.KDTree(len(points))
    for i, p in enumerate(points):
        kd.insert(p, i)
    timed("kd-tree balance, 1,000,000 points", kd.balance)
spots = [point() for _ in range(100000)]
for _ in range(runs):
    timed("kd-tree, 100,000 nearest", lambda: [kd.find(s) for s in spots])

for name, t in times.items():
    t.sort()
    print(f"BASE {name}: {t[len(t) // 2]:.2f}")
