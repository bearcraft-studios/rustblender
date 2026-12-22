# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""A scene of many objects, or of one big mesh, for what a change costs, made in a real Blender.

    blender -b --factory-startup --python-exit-code 1 --python make_many_objects_scene.py -- OUT.blend OBJECTS GRID [CHANGED.blend]

OBJECTS meshes of their own, every fifth mirrored and subdivided, every tenth with an empty as its parent; and
"Grid", a mesh of GRID x GRID vertices with a Smooth modifier (0: none). Nothing in it comes from a user:
it only runs with all folders neutral, as the top of make_test_blends.py says. CHANGED is
the same file after the changes of app/src/program/upload_tests.rs.
"""

import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import neutral_folders  # noqa: E402

out, objects, grid, *changed = sys.argv[sys.argv.index("--") + 1:]
objects, grid = int(objects), int(grid)
neutral_folders.check(out, *changed)

bpy.data.objects.remove(bpy.data.objects["Cube"])
col = bpy.context.scene.collection
side = math.ceil(math.sqrt(max(objects, 1)))
for i in range(objects):
    x, y = i % side, i // side
    me = bpy.data.meshes.new(f"Mesh{i:04}")
    h = 0.3 + 0.1 * (i % 7)
    v = [(a, b, c * h) for c in (0, 1) for b in (-0.3, 0.3) for a in (-0.3, 0.3)]
    f = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (1, 3, 7, 5), (3, 2, 6, 7), (2, 0, 4, 6)]
    me.from_pydata(v, [], f)
    ob = bpy.data.objects.new(f"Object{i:04}", me)
    ob.location = (x - side / 2, y - side / 2, 0)
    col.objects.link(ob)
    if i % 5 == 0:
        ob.modifiers.new("Mirror", "MIRROR").use_axis = (False, False, True)
        ob.modifiers.new("Subdivision", "SUBSURF").levels = 1
    if i % 10 == 3:
        parent = bpy.data.objects.new(f"Parent{i:04}", None)
        parent.empty_display_size = 0.2
        parent.location = ob.location
        ob.location = (0, 0, 0)
        col.objects.link(parent)
        ob.parent = parent
if grid:
    n = grid
    me = bpy.data.meshes.new("Grid")
    v = [(x / n * 10 - 5, y / n * 10 - 5, 0.2 * math.sin(x * 0.1) * math.cos(y * 0.1)) for y in range(n) for x in range(n)]
    f = [(y * n + x, y * n + x + 1, (y + 1) * n + x + 1, (y + 1) * n + x) for y in range(n - 1) for x in range(n - 1)]
    me.from_pydata(v, [], f)
    ob = bpy.data.objects.new("Grid", me)
    ob.modifiers.new("Smooth", "SMOOTH").factor = 0.1
    col.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=out, compress=True, relative_remap=False)
if changed and grid:
    # As a script changes a big mesh: the points of a row, one after the other.
    vertices = bpy.data.meshes["Grid"].vertices
    for i in range(grid):
        vertices[grid * (grid // 2) + i].co.z = 1.5
if changed and objects:
    obs = bpy.data.objects
    obs["Object0007"].location[2] = 0.7
    bpy.data.meshes["Mesh0007"].vertices[3].co[2] = 0.8
    obs["Object0010"].location[2] = 0.6
    obs["Object0010"].modifiers["Subdivision"].levels = 2
    obs["Parent0013"].location[2] = 0.5
if changed:
    bpy.ops.wm.save_as_mainfile(filepath=changed[0], compress=True, relative_remap=False)
