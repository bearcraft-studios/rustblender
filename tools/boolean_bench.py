# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Shapes to cut with each other, and how long Blender's exact solver takes for them: Blender's side of
`boolean_bench` (crates/blenlib/examples/boolean_bench.rs).

    blender -b --factory-startup [-t 1] --python boolean_bench.py -- OUT.json [RUNS]

The times are those Blender itself gives for the modifier, medians in milliseconds.
"""

import json
import math
import statistics
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

argv = sys.argv[sys.argv.index("--") + 1:]
runs = int(argv[1]) if len(argv) > 1 else 5


def mesh(kind, detail, matrix):
    bm = bmesh.new()
    if kind == "ball":
        bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1.0)
    elif kind == "grid":
        bmesh.ops.create_grid(bm, x_segments=detail, y_segments=detail, size=1.0)
        # A closed plate with bumps.
        for v in bm.verts:
            v.co.z = 0.1 + 0.05 * math.sin(v.co.x * 9) * math.cos(v.co.y * 7)
        edges = [e for e in bm.edges if e.is_boundary]
        new = [g for g in bmesh.ops.extrude_edge_only(bm, edges=edges)["geom"] if isinstance(g, bmesh.types.BMVert)]
        for v in new:
            v.co.z = -1.0
        bmesh.ops.contextual_create(bm, geom=[e for e in bm.edges if e.is_boundary])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    else:
        bmesh.ops.create_cube(bm, size=2.0)
    bm.transform(matrix)
    me = bpy.data.meshes.new(kind)
    bm.to_mesh(me)
    bm.free()
    return me


def at(x, y, z, turn=(0, 0, 0), size=1.0):
    return Matrix.LocRotScale(Vector((x, y, z)), Euler(turn), Vector((size,) * 3))


cases = []
for name, a, b, operation in [
        ("balls of 1,280 faces", ("ball", 4, at(0, 0, 0)), ("ball", 4, at(0.7, 0.3, 0.1)), "UNION"),
        ("balls of 20,480 faces", ("ball", 6, at(0, 0, 0)), ("ball", 6, at(0.7, 0.3, 0.1)), "UNION"),
        ("a cube out of a ball of 20,480", ("ball", 6, at(0, 0, 0)), ("cube", 0, at(0.6, 0.5, 0.4, (0.3, 0.4, 0.5))), "DIFFERENCE"),
        ("a ball out of a plate of 40,000", ("grid", 200, at(0, 0, 0)), ("ball", 5, at(0.2, 0.1, 0.1, size=0.6)), "DIFFERENCE"),
        ("cubes", ("cube", 0, at(0, 0, 0)), ("cube", 0, at(1, 1, 1)), "UNION"),
]:
    meshes = [mesh(*a), mesh(*b)]
    objects = [bpy.data.objects.new("o", me) for me in meshes]
    for ob in objects:
        bpy.context.scene.collection.objects.link(ob)
    mod = objects[0].modifiers.new("b", "BOOLEAN")
    mod.solver, mod.operation, mod.object = "EXACT", operation, objects[1]
    times = []
    for _ in range(runs):
        objects[0].update_tag(refresh={"DATA"})
        bpy.context.view_layer.update()
        evaluated = objects[0].evaluated_get(bpy.context.evaluated_depsgraph_get())
        times.append(evaluated.modifiers[0].execution_time * 1e3)
    result = evaluated.data
    shapes = []
    for me in meshes:
        corners = [0] * len(me.loops)
        me.loops.foreach_get("edge_index", corners)
        shapes.append({"verts": [list(v.co) for v in me.vertices], "faces": [list(p.vertices) for p in me.polygons],
                       "corner_edges": corners, "edges": len(me.edges)})
    cases.append({"name": name, "operation": operation, "shapes": shapes, "ms": statistics.median(times),
                  "size": [len(result.vertices), len(result.polygons)]})
    print(f"{name}: {statistics.median(times):.1f} ms, {cases[-1]['size']}")
    for ob in objects:
        bpy.data.objects.remove(ob)
with open(argv[0], "w", encoding="utf-8") as f:
    json.dump({"cases": cases}, f)
