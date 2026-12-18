# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Every mesh's triangles as Blender tessellates them, as the oracle for our tessellation.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python dump_corner_tris.py -- FILE OUT.json

Writes {"blender_version": [...], "meshes": {name: [[corner, corner, corner], ...]}} with the
corner indices of `Mesh.loop_triangles` (the original's `corner_tris`, in face order).
"""

import json
import sys

import bpy

argv = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.open_mainfile(filepath=argv[0], load_ui=False)
out = {"blender_version": list(bpy.app.version), "meshes": {}}
for me in bpy.data.meshes:
    tris = me.loop_triangles
    flat = [0] * (len(tris) * 3)
    tris.foreach_get("loops", flat)
    out["meshes"][me.name] = [flat[i:i + 3] for i in range(0, len(flat), 3)]
with open(argv[1], "w", encoding="utf-8", newline="\n") as f:
    json.dump(out, f, sort_keys=True, separators=(",", ":"))
    f.write("\n")
