# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reference pictures of every solid mode option, from a real Blender's Workbench engine.

    blender -b --factory-startup --python-exit-code 1 --python workbench_reference.py -- \
        FILE.blend OUT_DIR WIDTH HEIGHT [MODE,MODE...] [--save-modes] [--png]

Each mode of `MODES` changes `scene.display` (and little else), saves the changed file as
`MODE.blend` when asked with `--save-modes`, renders through the scene camera and writes
`MODE.f32`: WIDTH x HEIGHT RGBA 32-bit floats, scene linear, top row first. With `--png` it writes
`MODE.png` instead: the same as 8-bit sRGB with alpha (small, for the tests in crates/draw).
`modes.json` lists the settings of each mode, so that another renderer can set itself up the same way.
Besides the names in `MODES`, `matcap=NAME.exr` is a mode for any matcap.

The modes in `OPENGL_MODES` have to be drawn with `--gpu-backend opengl`: 5.3.1 never sets the
`force_shadowing` push constant of see-through surfaces, and its Vulkan backend passes whatever is in
memory, which is not 0, so they come out as if always in shadow. With OpenGL it is 0, as it is meant.
"""

import json
import os
import struct
import sys
import time
import zlib

import bpy
import gpu
import numpy as np

# name -> {RNA path from the scene: value}
BASE = {
    # Not lines: which pixels a line covers is up to the driver where wgpu is concerned.
    "render.hair_type": "STRIP",
    "display.render_aa": "OFF",
    "display.shading.light": "STUDIO",
    "display.shading.studio_light": "Default",
    "display.shading.color_type": "MATERIAL",
    "display.shading.single_color": (0.8, 0.8, 0.8),
    "display.shading.show_object_outline": False,
    "display.shading.show_shadows": False,
    "display.shading.show_cavity": False,
    "display.shading.show_specular_highlight": True,
    "display.shading.show_backface_culling": False,
    "display.shading.show_xray": False,
    "display.shading.use_dof": False,
    "display.shading.use_world_space_lighting": False,
}
S = "display.shading."
MODES = {
    "studio": {},
    "studio_no_specular": {S + "show_specular_highlight": False},
    "studio_outdoor": {S + "studio_light": "outdoor.sl"},
    "studio_paint": {S + "studio_light": "paint.sl"},
    "studio_rim": {S + "studio_light": "rim.sl"},
    "studio_studio": {S + "studio_light": "studio.sl"},
    "studio_world_space": {S + "use_world_space_lighting": True, S + "studiolight_rotate_z": 0.7},
    "flat": {S + "light": "FLAT"},
    "matcap_basic": {S + "light": "MATCAP", S + "studio_light": "basic_dark.exr"},
    "matcap_clay": {S + "light": "MATCAP", S + "studio_light": "clay_studio.exr"},
    "matcap_normal": {S + "light": "MATCAP", S + "studio_light": "check_normal+y.exr"},
    "matcap_metal": {S + "light": "MATCAP", S + "studio_light": "metal_carpaint.exr"},
    "color_single": {S + "color_type": "SINGLE", S + "single_color": (0.3, 0.5, 0.7)},
    "color_object": {S + "color_type": "OBJECT"},
    "color_random": {S + "color_type": "RANDOM"},
    "color_vertex": {S + "color_type": "VERTEX"},
    "color_texture": {S + "color_type": "TEXTURE"},
    "cavity_world": {S + "show_cavity": True, S + "cavity_type": "WORLD"},
    "cavity_screen": {S + "show_cavity": True, S + "cavity_type": "SCREEN"},
    "cavity_both": {
        S + "show_cavity": True, S + "cavity_type": "BOTH", S + "cavity_ridge_factor": 2.0,
        S + "cavity_valley_factor": 1.5, S + "curvature_ridge_factor": 1.6, S + "curvature_valley_factor": 1.4},
    "shadow": {S + "show_shadows": True, S + "shadow_intensity": 0.6},
    "shadow_low_sun": {
        S + "show_shadows": True, S + "shadow_intensity": 0.8, "display.light_direction": (0.7, 0.5, 0.4),
        "display.shadow_shift": 0.1, "display.shadow_focus": 0.3},
    "outline": {S + "show_object_outline": True, S + "object_outline_color": (0.1, 0.0, 0.4)},
    "culling": {S + "show_backface_culling": True},
    "culling_shadow": {S + "show_backface_culling": True, S + "show_shadows": True},
    "xray": {S + "show_xray": True, S + "xray_alpha": 0.5},
    "xray_outline_matcap": {
        S + "show_xray": True, S + "xray_alpha": 0.3, S + "light": "MATCAP", S + "studio_light": "ceramic_dark.exr",
        S + "show_object_outline": True},
    "dof": {S + "use_dof": True},
    "aa_fxaa": {"display.render_aa": "FXAA"},
    "aa_5": {"display.render_aa": "5"},
    "aa_8": {"display.render_aa": "8"},
    "aa_11": {"display.render_aa": "11"},
    "aa_16": {"display.render_aa": "16"},
    "aa_32": {"display.render_aa": "32"},
    "ortho": {"camera.data.type": "ORTHO", "camera.data.ortho_scale": 9.0},
    "ortho_shadow_cavity": {
        "camera.data.type": "ORTHO", "camera.data.ortho_scale": 9.0, S + "show_shadows": True,
        S + "show_cavity": True, S + "cavity_type": "BOTH"},
    "curves_strand": {"render.hair_type": "STRAND"},
    "curves_cylinder": {"render.hair_type": "CYLINDER"},
    "curves_xray": {"render.hair_type": "CYLINDER", S + "show_xray": True},
    "film_transparent": {"render.film_transparent": True, "display.render_aa": "8"},
    "everything": {
        "display.render_aa": "8", S + "show_shadows": True, S + "show_cavity": True, S + "cavity_type": "BOTH",
        S + "show_object_outline": True, S + "use_dof": True},
}

OPENGL_MODES = [m for m, settings in MODES.items() if settings.get(S + "show_shadows")]


def write_png(path, linear):
    """Writes scene linear RGBA floats, top row first, as 8-bit sRGB."""
    c = np.clip(linear[..., :3], 0.0, 1.0)
    c = np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1.0 / 2.4) - 0.055)
    px = np.concatenate([c, np.clip(linear[..., 3:], 0.0, 1.0)], axis=2)
    px = (px * 255.0 + 0.5).astype(np.uint8)
    height, width = px.shape[:2]
    rows = b"".join(b"\0" + px[y].tobytes() for y in range(height))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def apply(scene, settings):
    # The kind of light first: it decides which lights there are to choose from.
    for path, value in sorted(settings.items(), key=lambda s: s[0] != S + "light"):
        *owner, prop = path.split(".")
        o = scene
        for p in owner:
            o = getattr(o, p)
        setattr(o, prop, value)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    save_modes = "--save-modes" in argv
    as_png = "--png" in argv
    argv = [a for a in argv if not a.startswith("--")]
    path, out, width, height = argv[0], argv[1], int(argv[2]), int(argv[3])
    wanted = argv[4].split(",") if len(argv) > 4 else list(MODES)
    gpu.init()
    if gpu.platform.backend_type_get() != "OPENGL":
        late = [m for m in wanted if m in OPENGL_MODES]
        wanted = [m for m in wanted if m not in OPENGL_MODES]
        if late:
            print("WBREF still to draw with --gpu-backend opengl: " + ",".join(late))
    os.makedirs(out, exist_ok=True)
    listing = {}
    # A second run (the OpenGL modes) adds to the list of the first.
    list_path = os.path.join(out, "modes.json")
    if os.path.exists(list_path):
        with open(list_path) as f:
            listing = json.load(f)["modes"]
    system = bpy.context.preferences.system
    for name in dir(system):
        if "workbench" in name:
            print("WBREF preference", name, getattr(system, name))
            setattr(system, name, False)
    for mode in wanted:
        bpy.ops.wm.open_mainfile(filepath=path)
        scene = bpy.context.scene
        scene.render.engine = "BLENDER_WORKBENCH"
        scene.render.resolution_x = width
        scene.render.resolution_y = height
        scene.render.resolution_percentage = 100
        scene.render.dither_intensity = 0.0
        changes = MODES.get(mode)
        if changes is None and mode.startswith("matcap="):
            changes = {S + "light": "MATCAP", S + "studio_light": mode.split("=", 1)[1]}
        settings = {**BASE, **changes}
        try:
            apply(scene, settings)
        except (TypeError, AttributeError) as e:
            raise SystemExit("WBREF %s: %s" % (mode, e)) from e
        if save_modes:
            bpy.ops.wm.save_as_mainfile(
                filepath=os.path.join(out, mode + ".blend"), compress=True, copy=True, check_existing=False)
        im = scene.render.image_settings
        im.file_format = "OPEN_EXR"
        im.color_mode = "RGBA"
        im.color_depth = "32"
        im.exr_codec = "NONE"
        exr = os.path.join(out, mode + ".exr")
        scene.render.filepath = exr
        t0 = time.perf_counter()
        bpy.ops.render.render(write_still=True)
        ms = (time.perf_counter() - t0) * 1e3
        img = bpy.data.images.load(exr)
        img.colorspace_settings.name = "Non-Color"
        px = np.empty(width * height * 4, dtype=np.float32)
        img.pixels.foreach_get(px)
        px = px.reshape(height, width, 4)[::-1]
        if as_png:
            write_png(os.path.join(out, mode + ".png"), px)
        else:
            px.tofile(os.path.join(out, mode + ".f32"))
        bpy.data.images.remove(img)
        os.remove(exr)
        listing[mode] = changes
        print("WBREF %s %.1f ms" % (mode, ms))
    listing = {m: listing[m] for m in sorted(listing)}
    with open(list_path, "w", newline="\n") as f:
        json.dump({"width": width, "height": height, "base": BASE, "modes": listing}, f, indent=1)


main()
