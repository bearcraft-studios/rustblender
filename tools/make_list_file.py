# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""v503_lists.blend: a cube with more vertex groups than their list has rows, shown in the Properties editor.

    blender -b --factory-startup --python make_list_file.py -- OUT_FOLDER

In a folder of no one's, as make_test_blends.py says.
"""

import os
import sys

import bpy

out = sys.argv[sys.argv.index("--") + 1]
bpy.ops.wm.read_factory_settings()
cube = bpy.data.objects["Cube"]
for name in ("Spine", "arm.L", "Arm.R", "hand.L", "Hand.R", "head", "Neck", "leg.L", "Leg.R", "foot.L", "Foot.R", "jaw", "Tail", "eye"):
    cube.vertex_groups.new(name=name)
cube.vertex_groups.active_index = 3
cube.vertex_groups[4].lock_weight = True
for area in bpy.context.window_manager.windows[0].screen.areas:
    if area.type == "PROPERTIES":
        area.spaces.active.context = "DATA"
bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(os.path.join(out, "v503_lists.blend")), copy=True, compress=True)
