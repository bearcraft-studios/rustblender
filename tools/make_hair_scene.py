# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes a ball with hair for timing: OUT.blend with COUNT hairs of 8 points each.

    blender -b --factory-startup --python tools/make_hair_scene.py -- OUT.blend COUNT

The original draws each hair as 84 lines (its resolution is 12).
"""

import sys

import bpy
import numpy as np


def main():
    out, count = sys.argv[sys.argv.index("--") + 1 :][:2]
    count = int(count)
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    rng = np.random.default_rng(1)
    roots = rng.normal(size=(count, 3))
    roots /= np.linalg.norm(roots, axis=1)[:, None]
    along = np.linspace(0, 1, 8)[None, :, None]
    bend = rng.normal(size=(count, 1, 3)) * 0.25
    points = roots[:, None, :] * (1 + 0.8 * along) + bend * along**2 + np.array([0, 0, -0.4]) * along**2
    hair = bpy.data.hair_curves.new("hair")
    hair.add_curves([8] * count)
    hair.attributes["position"].data.foreach_set("vector", points.astype(np.float32).ravel())
    hair.attributes.new("radius", "FLOAT", "POINT").data.foreach_set("value", np.full(count * 8, 0.002, np.float32))
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("hair", hair))
    bpy.context.view_layer.update()
    bpy.ops.wm.save_as_mainfile(filepath=out, compress=True)


main()
