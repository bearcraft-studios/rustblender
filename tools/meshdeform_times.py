# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""How long Blender takes to bind Mesh Deform, for `times_of_a_bind` of `crates/modifiers/src/meshlaplacian.rs`.

    blender -b --factory-startup --python-exit-code 1 --python meshdeform_times.py
"""

import math
import time

import bpy

vert = lambda i, j: (i % 16) * 8 + j % 8
cos, faces = [], []
for i in range(16):
    for j in range(8):
        a, b = i * math.tau / 16, j * math.tau / 8
        r = 2 + 0.8 * math.cos(b)
        cos.append((r * math.cos(a), r * math.sin(a), 0.8 * math.sin(b)))
        faces.append((vert(i, j), vert(i + 1, j), vert(i + 1, j + 1), vert(i, j + 1)))
made = []
for name, parts in (
    ("Cage", (cos, [], faces)),
    ("Points", ([(i % 100 * 0.056 - 2.8, i // 100 * 0.056 - 2.8, 0.1) for i in range(10_000)], [], [])),
):
    me = bpy.data.meshes.new(name)
    me.from_pydata(*parts)
    made.append(bpy.data.objects.new(name, me))
    bpy.context.scene.collection.objects.link(made[-1])
cage, points = made
bpy.context.view_layer.objects.active = points
for precision, dynamic in ((4, False), (5, False), (5, True), (6, False)):
    points.modifiers.clear()
    md = points.modifiers.new("Cage", "MESH_DEFORM")
    md.object, md.precision, md.use_dynamic_bind = cage, precision, dynamic
    bpy.context.view_layer.update()
    start = time.perf_counter()
    assert bpy.ops.object.meshdeform_bind(modifier=md.name) == {"FINISHED"} and md.is_bound
    print(f"precision {precision}, dynamic {dynamic}: {time.perf_counter() - start:.3f} s")
