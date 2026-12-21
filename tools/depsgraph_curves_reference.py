# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""The meshes Blender's dependency graph makes of the legacy curves, surfaces and metaballs of a file, for
`crates/depsgraph/tests/curves.rs`.

    blender -b --factory-startup --python-exit-code 1 --python depsgraph_curves_reference.py -- FILE.blend OUT.json.gz

Writes {"blender": version, "objects": {name: {"type", "world": 16 numbers, "mesh": mesh or null, "n": corner normals
(hexadecimal 32 bit floats)}}}, the meshes as in `bmesh_reference.py`: what `Object.to_mesh()` gives for the evaluated
object, which is the mesh of its geometry set that the drawing code draws. The file is read as it is, so both sides
start from the same bytes.
"""

import gzip
import json
import os
import sys

import bpy

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import bmesh_reference as ref  # noqa: E402


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    bpy.ops.wm.open_mainfile(filepath=args[0])
    graph = bpy.context.evaluated_depsgraph_get()
    objects = {}
    for ob in bpy.context.scene.objects:
        if ob.type not in {"CURVE", "SURFACE", "FONT", "META"}:
            continue
        ev = ob.evaluated_get(graph)
        row = {"type": ob.type, "world": [x for col in ev.matrix_world.transposed() for x in col], "mesh": None}
        me = ev.to_mesh()
        if me is not None and len(me.vertices):
            row["mesh"] = ref.dump(me)
            normals = [0.0] * (len(me.loops) * 3)
            me.corner_normals.foreach_get("vector", normals)
            row["n"] = ref.floats(normals)
        ev.to_mesh_clear()
        objects[ob.name] = row
    doc = {"blender": bpy.app.version_string, "objects": objects}
    with gzip.GzipFile(args[1], "wb", 9, mtime=0) as f:
        f.write(json.dumps(doc, separators=(",", ":")).encode())
    print("CURVES", len(objects), "objects", sorted((k, v["mesh"] is not None) for k, v in objects.items()))


main()
