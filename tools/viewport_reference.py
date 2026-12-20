# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Draws the 3D view of a file as the original's viewport does, for `workbench_modes --viewport`.

    blender -b FILE --python tools/viewport_reference.py -- OUT_DIR WIDTH HEIGHT [MODE,...]

Moves the first 3D view to the scene's camera, sets the solid mode up as each mode says and draws
it off screen without overlays, with the viewport anti-aliasing of the default preferences (eight
samples). Writes MODE.f32 (scene linear RGBA, top row first) and MODE.blend, the file with these
view settings. The background is drawn by the overlay engine, overlays or not, in the colour set.
"""

import ctypes
import math
import os
import sys

import bpy
import gpu
import numpy as np
from mathutils import Matrix

BASE = {
    "light": "STUDIO", "studio_light": "Default", "color_type": "MATERIAL", "background_type": "VIEWPORT",
    "background_color": (0.2, 0.25, 0.3), "show_cavity": False, "cavity_type": "WORLD", "show_shadows": False,
    "show_xray": False, "show_object_outline": False, "show_specular_highlight": True,
    "use_world_space_lighting": False, "show_backface_culling": False, "xray_alpha": 0.5,
}
MODES = {
    "view_solid": {},
    "view_world_background": {"background_type": "WORLD"},
    "view_matcap": {"light": "MATCAP", "studio_light": "check_normal+y.exr"},
    "view_matcap_flip": {"light": "MATCAP", "studio_light": "check_normal+y.exr", "FLAG": 1 << 6},
    "view_flat_random": {"light": "FLAT", "color_type": "RANDOM"},
    "view_attribute": {"color_type": "VERTEX"},
    "view_texture": {"color_type": "TEXTURE"},
    "view_cavity": {"show_cavity": True, "cavity_type": "BOTH"},
    "view_outline": {"show_object_outline": True},
    "view_xray": {"show_xray": True, "xray_alpha": 0.3},
    "view_world_lighting": {"use_world_space_lighting": True, "studiolight_rotate_z": 1.0, "studio_light": "outdoor.sl"},
}


def add_shading_flag(shading, flag):
    """Sets a bit of `View3DShading.flag` that only an operator of the window can reach."""
    # Its offset in Blender 5.3 (its SDNA), checked with a bit that Python does give.
    value = ctypes.c_short.from_address(shading.as_pointer() + 4)
    cavity = 1 << 5
    if bpy.app.version[:2] != (5, 3) or bool(value.value & cavity) != shading.show_cavity:
        raise RuntimeError("View3DShading is not laid out as in Blender 5.3")
    value.value |= flag


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :]
    out, width, height = argv[0], int(argv[1]), int(argv[2])
    modes = argv[3].split(",") if len(argv) > 3 else list(MODES)
    os.makedirs(out, exist_ok=True)
    gpu.init()
    screens = [bpy.context.screen] + list(bpy.data.screens)
    area = next(a for s in screens if s for a in s.areas if a.type == "VIEW_3D")
    region = next(r for r in area.regions if r.type == "WINDOW")
    space = area.spaces.active
    scene, layer = bpy.context.scene, bpy.context.view_layer
    space.shading.type = "SOLID"
    space.overlay.show_overlays = False
    scene.render.hair_type = "STRIP"
    layer.update()
    r3d = space.region_3d
    r3d.view_perspective = "PERSP"
    r3d.view_matrix = scene.camera.matrix_world.inverted()
    r3d.update()
    near, far = space.clip_start, space.clip_end
    x = near * 36.0 / space.lens
    y = x * height / width
    winmat = Matrix(
        (
            (near / x, 0, 0, 0),
            (0, near / y, 0, 0),
            (0, 0, -(far + near) / (far - near), -2 * far * near / (far - near)),
            (0, 0, -1, 0),
        )
    )
    for mode in modes:
        settings = {**BASE, **MODES[mode]}
        # The kind of light first: it decides which lights there are to choose from.
        for name, value in sorted(settings.items(), key=lambda s: s[0] != "light"):
            if name != "FLAG":
                setattr(space.shading, name, value)
        add_shading_flag(space.shading, settings.get("FLAG", 0))
        offscreen = gpu.types.GPUOffScreen(width, height, format="RGBA16F")
        offscreen.draw_view3d(scene, layer, space, region, r3d.view_matrix, winmat, do_color_management=False)
        with offscreen.bind():
            data = gpu.state.active_framebuffer_get().read_color(0, 0, width, height, 4, 0, "FLOAT")
        data.dimensions = width * height * 4
        pixels = np.array(data, np.float32).reshape(height, width, 4)[::-1]
        pixels.tofile(os.path.join(out, mode + ".f32"))
        offscreen.free()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, mode + ".blend"), copy=True)
        if "FLAG" in settings:
            ctypes.c_short.from_address(space.shading.as_pointer() + 4).value &= ~settings["FLAG"]
        print("VIEWREF", mode, pixels[0, 0], pixels[height // 2, width // 2])


main()
