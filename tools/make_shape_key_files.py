# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Files whose Properties editor shows a mesh's shape keys: v503_shape_keys_few.blend (relative keys, fewer
than the list has rows) and v503_shape_keys_many.blend (absolute keys, more than it has).

    blender -b --factory-startup --python make_shape_key_files.py -- OUT_FOLDER

In a folder of no one's, as make_test_blends.py says. draw_ui.py --buttons then writes the buttons Blender has.
"""

import os
import sys

import bpy

out = sys.argv[sys.argv.index("--") + 1]
for name, count in (("few", 3), ("many", 6)):
    bpy.ops.wm.read_factory_settings()
    cube = bpy.data.objects["Cube"]
    for n in range(count):
        cube.shape_key_add(name=f"key {n}" if n else "Basis")
    keys = cube.data.shape_keys
    keys.use_relative = name == "few"
    blocks = keys.key_blocks
    blocks[1].value = 0.25
    blocks[2].mute = True
    blocks[2].lock_shape = True
    cube.active_shape_key_index = 1
    for area in bpy.context.window_manager.windows[0].screen.areas:
        if area.type == "PROPERTIES":
            area.spaces.active.context = "DATA"
    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(os.path.join(out, f"v503_shape_keys_{name}.blend")), copy=True, compress=True)
