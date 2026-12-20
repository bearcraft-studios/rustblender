# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later

"""A scene the depsgraph has to evaluate before it can be drawn, and the original's pictures of it.

blender -b --factory-startup --python depsgraph_picture_reference.py -- OUT

Builds v503_graph_picture.blend (meshes through modifiers, one animated by the frame; vertex and
collection instances; a rig posed by an action with an object on a bone; an object moved by
keys), saves it at frame 1 and renders it through its camera with the Workbench engine at frames
1 and 12, as PNGs (8-bit sRGB, top row first) beside it; then the same scene without a world
(v503_graph_noworld.blend) at frame 1. Lines and anti-aliasing are left out:
which pixels a line covers is the driver's choice.
"""

import math
import os
import struct
import sys
import zlib

import bpy
import numpy as np

WIDTH, HEIGHT = 320, 240
FRAMES = (1, 12)


def write_png(path, linear):
    """Scene linear RGBA floats, top row first, as 8-bit sRGB (as workbench_reference.py writes them)."""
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


def material(name, color):
    m = bpy.data.materials.new(name)
    m.diffuse_color = (*color, 1.0)
    return m


def mesh_object(name, make, location, color, collection=None):
    make()
    ob = bpy.context.active_object
    ob.name = name
    ob.location = location
    ob.data.materials.append(material(name, color))
    if collection is not None:
        for c in ob.users_collection:
            c.objects.unlink(ob)
        collection.objects.link(ob)
    return ob


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end = 1, 24
    scene.world = bpy.data.worlds.new("World")
    scene.world.color = (0.05, 0.05, 0.05)
    ops = bpy.ops.mesh

    # Modifiers: subdivided and bevelled, repeated and mirrored, a wave that moves with the frame.
    sub = mesh_object("Subsurf", lambda: ops.primitive_cube_add(size=1.2), (-3.0, 0.0, 0.6), (0.8, 0.3, 0.2))
    sub.modifiers.new("Bevel", "BEVEL").width = 0.15
    s = sub.modifiers.new("Subsurf", "SUBSURF")
    s.levels = s.render_levels = 2
    arr = mesh_object("Arrayed", lambda: ops.primitive_cube_add(size=0.5), (-1.2, -1.5, 0.25), (0.2, 0.6, 0.8))
    a = arr.modifiers.new("Array", "ARRAY")
    a.count = 3
    a.relative_offset_displace = (1.3, 0.0, 0.0)
    m = arr.modifiers.new("Mirror", "MIRROR")
    m.use_axis = (False, True, False)
    m.mirror_object = None
    wave = mesh_object("Waved", lambda: ops.primitive_grid_add(x_subdivisions=24, y_subdivisions=24, size=2.4),
                       (0.0, 2.2, 0.0), (0.5, 0.7, 0.3))
    w = wave.modifiers.new("Wave", "WAVE")
    w.height, w.width, w.speed = 0.3, 0.8, 0.1
    wave.modifiers.new("Solidify", "SOLIDIFY").thickness = 0.08

    # Instances: a small sphere on every vertex of a plane, and a collection twice over.
    verts = mesh_object("Instancer", lambda: ops.primitive_plane_add(size=1.4), (2.6, 1.2, 0.4), (0.7, 0.7, 0.7))
    verts.instance_type = "VERTS"
    ball = mesh_object("Ball", lambda: ops.primitive_ico_sphere_add(subdivisions=2, radius=0.22), (0, 0, 0),
                       (0.9, 0.8, 0.2))
    ball.parent = verts
    group = bpy.data.collections.new("Group")
    mesh_object("Cone", lambda: ops.primitive_cone_add(radius1=0.35, depth=0.8), (0.0, 0.0, 0.4), (0.6, 0.2, 0.7),
                group)
    for i, place in enumerate([(2.2, -1.4, 0.0), (3.4, -0.6, 0.0)]):
        e = bpy.data.objects.new("Instance%d" % i, None)
        e.instance_type = "COLLECTION"
        e.instance_collection = group
        e.location = place
        e.rotation_euler = (0.0, 0.0, 0.6 * i)
        scene.collection.objects.link(e)

    # A rig posed by an action, with a box on its last bone.
    arm = bpy.data.armatures.new("Rig")
    rig = bpy.data.objects.new("Rig", arm)
    scene.collection.objects.link(rig)
    rig.location = (0.8, -0.4, 0.0)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    root = arm.edit_bones.new("Root")
    root.head, root.tail = (0, 0, 0), (0, 0, 1.0)
    tip = arm.edit_bones.new("Tip")
    tip.head, tip.tail, tip.parent = (0, 0, 1.0), (0, 0, 1.8), root
    bpy.ops.object.mode_set(mode="OBJECT")
    for frame, angle in [(1, 0.0), (12, 50.0), (24, -30.0)]:
        for name, factor in [("Root", 0.5), ("Tip", 1.0)]:
            pb = rig.pose.bones[name]
            pb.rotation_mode = "XYZ"
            pb.rotation_euler = (math.radians(angle * factor), 0.0, 0.0)
            pb.keyframe_insert("rotation_euler", frame=frame)
    box = mesh_object("OnBone", lambda: ops.primitive_cube_add(size=0.4), (0, 0, 0), (0.3, 0.3, 0.9))
    box.parent, box.parent_type, box.parent_bone = rig, "BONE", "Tip"
    box.location = (0.0, 0.2, 0.0)

    # An object moved by keys.
    mover = mesh_object("Mover", lambda: ops.primitive_cylinder_add(radius=0.3, depth=0.6), (-2.0, 2.0, 0.3),
                        (0.9, 0.5, 0.6))
    for frame, x in [(1, -2.0), (24, 1.5)]:
        mover.location.x = x
        mover.keyframe_insert("location", index=0, frame=frame)

    mesh_object("Floor", lambda: ops.primitive_plane_add(size=9.0), (0.0, 0.0, 0.0), (0.4, 0.4, 0.4))
    cam = bpy.data.objects.new("Camera", bpy.data.cameras.new("Camera"))
    scene.collection.objects.link(cam)
    cam.location = (7.5, -7.5, 6.0)
    cam.rotation_euler = (math.radians(60.0), 0.0, math.radians(45.0))
    scene.camera = cam
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x, scene.render.resolution_y = WIDTH, HEIGHT
    scene.render.resolution_percentage = 100
    scene.render.dither_intensity = 0.0
    scene.display.render_aa = "OFF"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "MATERIAL"
    scene.frame_set(1)
    return scene


def render(scene, out, frame, name="v503_graph_picture"):
    scene.frame_set(frame)
    im = scene.render.image_settings
    im.file_format, im.color_mode, im.color_depth, im.exr_codec = "OPEN_EXR", "RGBA", "32", "NONE"
    exr = os.path.join(out, "frame.exr")
    scene.render.filepath = exr
    bpy.ops.render.render(write_still=True)
    img = bpy.data.images.load(exr)
    img.colorspace_settings.name = "Non-Color"
    px = np.empty(WIDTH * HEIGHT * 4, dtype=np.float32)
    img.pixels.foreach_get(px)
    write_png(os.path.join(out, "%s_%02d.png" % (name, frame)), px.reshape(HEIGHT, WIDTH, 4)[::-1])
    bpy.data.images.remove(img)
    os.remove(exr)


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    scene = build()
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_picture.blend"), compress=True)
    for frame in FRAMES:
        render(scene, out, frame)
    # Without a world the Workbench engine's background stays transparent black
    # (workbench_state.cc: `background_color = float4(0)` unless there is a world).
    scene.world = None
    scene.frame_set(1)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_noworld.blend"), compress=True)
    render(scene, out, 1, "v503_graph_noworld")
    print("GRAPHPIC done")


main()
