# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Times the original's own 3D view on a file, off screen, for our frame times to be held against.

    blender -b FILE --python tools/blender_view_times.py -- [WIDTH HEIGHT [FRAMES [MODE,...]]]

Draws the first 3D view of the file's screen with `GPUOffScreen.draw_view3d`, which works without
a window, while the view turns a little every frame (the same turn as the `frame_times` example of
crates/draw). Each frame is read back by one pixel, so its time holds the GPU's work. Prints the
first frame (the caches are built in it) and the middle one of the rest.

An off-screen draw always gathers all samples of the viewport anti-aliasing preference, so it is
timed with one sample (what a frame costs while the user turns the view) and with eight.
"""

import math
import statistics
import sys
import time

import bpy
import gpu
from mathutils import Matrix

MODES = {
    "solid": {},
    "cavity": {"show_cavity": True, "cavity_type": "BOTH"},
    "shadow": {"show_shadows": True},
    "xray": {"show_xray": True},
    # With overlays only: wires over the surfaces, and the wireframe mode.
    "wires": {"WIRES": True},
    "wire": {"type": "WIREFRAME"},
}


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    width, height = (int(argv[0]), int(argv[1])) if len(argv) > 1 else (1574, 954)
    frames = int(argv[2]) if len(argv) > 2 else 30
    modes = argv[3].split(",") if len(argv) > 3 else list(MODES)
    gpu.init()
    print("WBTIME backend", gpu.platform.backend_type_get(), width, height)
    screens = [bpy.context.screen] + list(bpy.data.screens)
    area = next(a for s in screens if s for a in s.areas if a.type == "VIEW_3D")
    region = next(r for r in area.regions if r.type == "WINDOW")
    space = area.spaces.active
    space.shading.type = "SOLID"
    scene, layer = bpy.context.scene, bpy.context.view_layer
    near, far = space.clip_start, space.clip_end
    # The window matrix of a view this size: the sensor is 72 mm wide in a 3D view.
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
    base = space.region_3d.view_matrix.copy()
    offscreen = gpu.types.GPUOffScreen(width, height)

    def frame(i):
        view = base @ Matrix.Rotation(math.radians(0.5 * i), 4, "Z")
        t = time.perf_counter()
        offscreen.draw_view3d(scene, layer, space, region, view, winmat, do_color_management=False)
        with offscreen.bind():
            gpu.state.active_framebuffer_get().read_color(0, 0, 1, 1, 4, 0, "UBYTE")
        return (time.perf_counter() - t) * 1000

    shading = space.shading
    prefs = bpy.context.preferences.system
    for samples, overlays in (("FXAA", False), ("8", False), ("FXAA", True)):
        prefs.viewport_aa = samples
        space.overlay.show_overlays = overlays
        for mode in modes:
            if mode.startswith("wire") and not overlays:
                continue
            shading.type = "SOLID"
            shading.show_cavity = shading.show_shadows = shading.show_xray = False
            space.overlay.show_wireframes = "WIRES" in MODES[mode]
            for k, v in MODES[mode].items():
                if k != "WIRES":
                    setattr(shading, k, v)
            times = [frame(i) for i in range(frames + 1)]
            print(
                "WBTIME %-8s samples %s overlays %-3s first %8.2f ms, then %7.2f ms (%.2f-%.2f)"
                % (
                    mode,
                    "1" if samples == "FXAA" else samples,
                    "on" if overlays else "off",
                    times[0],
                    statistics.median(times[1:]),
                    min(times[1:]),
                    max(times[1:]),
                )
            )
    offscreen.free()


main()
