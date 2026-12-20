# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What the original's Python gives of a mesh's vertex buffers, for crates/draw/tests/extraction.rs.

    blender -b FILE --python tools/dump_extraction.py -- OUT.json

Writes OUT.json, and beside it OUT.bin: one record per drawn triangle corner of every mesh, deflated
(zlib) little-endian floats. A record is position (3), normal (3), active colour in linear space (4)
and active UV map (2); colours and UVs are zero for meshes without. Triangles are in the order they
are drawn: by material slot, and in face order in each.
"""

import json
import os
import sys
import zlib

import bpy
import numpy as np


def corner_values(mesh, attribute, size, member):
    data = np.empty(len(attribute.data) * size, np.float32)
    attribute.data.foreach_get(member, data)
    data = data.reshape(-1, size)
    if attribute.domain == "POINT":
        verts = np.empty(len(mesh.loops), np.int32)
        mesh.loops.foreach_get("vertex_index", verts)
        return data[verts]
    assert attribute.domain == "CORNER", attribute.domain
    return data


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    records, meshes, at = [], {}, 0
    for mesh in sorted(bpy.data.meshes, key=lambda m: m.name):
        mesh.calc_loop_triangles()
        tris = mesh.loop_triangles
        n = len(tris)
        corners = np.empty(n * 3, np.int32)
        tris.foreach_get("loops", corners)
        slots = np.empty(n, np.int32)
        tris.foreach_get("material_index", slots)
        last = max(len(mesh.materials), 1) - 1
        order = np.argsort(np.clip(slots, 0, last), kind="stable")
        corners = corners.reshape(-1, 3)[order].ravel()
        verts = np.empty(len(mesh.loops), np.int32)
        mesh.loops.foreach_get("vertex_index", verts)
        positions = np.empty(len(mesh.vertices) * 3, np.float32)
        mesh.vertices.foreach_get("co", positions)
        normals = np.empty(len(mesh.loops) * 3, np.float32)
        mesh.corner_normals.foreach_get("vector", normals)
        row = np.zeros((n * 3, 12), np.float32)
        row[:, 0:3] = positions.reshape(-1, 3)[verts[corners]]
        row[:, 3:6] = normals.reshape(-1, 3)[corners]
        color = mesh.color_attributes.active_color
        if color:
            row[:, 6:10] = corner_values(mesh, color, 4, "color")[corners]
        uv = mesh.uv_layers.active
        if uv:
            data = np.empty(len(mesh.loops) * 2, np.float32)
            uv.uv.foreach_get("vector", data)
            row[:, 10:12] = data.reshape(-1, 2)[corners]
        records.append(row.astype("<f4"))
        meshes[mesh.name] = {
            "first": at,
            "corners": n * 3,
            "slots": max(len(mesh.materials), 1),
            "color": color.name if color else None,
            "uv": uv.name if uv else None,
        }
        at += n * 3
    with open(out, "w", newline="\n") as f:
        json.dump({"blender_version": list(bpy.app.version), "meshes": meshes}, f, indent=1)
    with open(os.path.splitext(out)[0] + ".bin", "wb") as f:
        f.write(zlib.compress(np.concatenate(records).tobytes(), 9))


main()
