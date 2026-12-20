# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Blender's side of `displist_bench` (crates/blenkernel/examples/displist_bench.rs).

    blender -b --factory-startup [-t 1] --python displist_bench.py

The same curves, evaluated again after a change. That copies the curve first, which the time of a curve
that stays one shows: it has the copy and little else.
"""

import math
import time

import bpy


def run(what, ob):
    best = math.inf
    for _ in range(6):
        ob.data.update_tag()
        start = time.perf_counter()
        bpy.context.view_layer.update()
        best = min(best, (time.perf_counter() - start) * 1e3)
    evaluated = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
    me = evaluated.to_mesh()
    print(f"{what}: {best:.1f} ms, {len(me.vertices)} vertices, {len(me.polygons)} faces", flush=True)
    evaluated.to_mesh_clear()


def curve(name):
    cu = bpy.data.curves.new(name, "CURVE")
    ob = bpy.data.objects.new(name, cu)
    bpy.context.scene.collection.objects.link(ob)
    return ob, cu


bpy.ops.wm.read_factory_settings(use_empty=True)
ob, cu = curve("waves")
cu.dimensions = "3D"
for k in range(2000):
    sp = cu.splines.new("BEZIER")
    sp.bezier_points.add(7)
    sp.resolution_u, sp.use_smooth = 12, False
    for i, p in enumerate(sp.bezier_points):
        x, y, z = i, k * 0.3, -0.5 if i % 2 else 0.5
        p.handle_left_type = p.handle_right_type = "FREE"
        p.handle_left, p.co, p.handle_right = (x - 0.4, y, z), (x, y, z), (x + 0.4, y, z)
run("2,000 splines as curves", ob)
cu.bevel_depth, cu.bevel_resolution = 0.05, 4
run("2,000 splines with a round bevel", ob)
bpy.data.objects.remove(ob)

ob, cu = curve("stars")
cu.dimensions = "2D"
for k in range(2000):
    sp = cu.splines.new("POLY")
    sp.points.add(63)
    sp.use_cyclic_u, sp.use_smooth = True, False
    x, y, size = k // 2 % 40 * 2.5, k // 80 * 2.5, 0.4 if k % 2 else 1.0
    for i, p in enumerate(sp.points):
        r = size * 0.8 if i % 2 else size
        p.co = (x + r * math.cos(i * math.pi / 32), y + r * math.sin(i * math.pi / 32), 0, 1)
cu.fill_mode = "BOTH"
for what, cu.fill_solver in (("sweep line", "SWEEP_LINE"), ("triangulation", "CDT")):
    run(f"2,000 outlines filled by {what}", ob)
cu.extrude = 0.2
run("the same, extruded", ob)
bpy.data.objects.remove(ob)

bpy.ops.surface.primitive_nurbs_surface_surface_add()
ob = bpy.context.object
sp = ob.data.splines[0]
for i, p in enumerate(sp.points):
    p.co = (i % 4, i // 4, 0 if i % 3 else 1, 1)
sp.order_u = sp.order_v = 4
sp.use_endpoint_u = sp.use_endpoint_v = True
sp.resolution_u = sp.resolution_v = 250
run("a surface of 1,000 by 1,000", ob)
