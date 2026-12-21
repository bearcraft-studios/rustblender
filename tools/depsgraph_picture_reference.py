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

Then what the evaluated objects are drawn with, one file and pictures for each way of colouring
(v503_graph_attrs_<kind>.blend, frames in ATTR_KINDS): vertex colours and a packed texture on meshes
that modifiers rebuild, an object colour and a material animated by keys. Last, a rig whose bone
shape follows another bone (custom_tx) in v503_graph_boneshape.blend, and the matrices Blender
posed it with in v503_graph_boneshape.json (no picture: the Workbench engine does not draw bones).

Then the material of each slot, which an evaluated object takes from its evaluated data
(BKE_object_material_get_eval): a Boolean in Transfer mode brings its operand's materials, an object that
overrides a slot, one that overrides it with no material (v503_graph_materials.blend and its picture). The
slots of legacy curves, metaballs and volumes, with the names Blender gives them, are in
v503_graph_slots.json beside v503_graph_slots.blend (no picture: the Workbench engine draws what
those evaluate to, which is not ported yet).
With a last argument `curves`, only legacy curves and surfaces as meshes: v503_graph_curves.blend and its picture.
With a last argument `metaballs`, only metaball families as meshes: v503_graph_metaballs.blend and its picture.
"""

import json
import math
import os
import struct
import sys
import zlib

import bpy
import numpy as np

WIDTH, HEIGHT = 320, 240
FRAMES = (1, 12)
# Colour type of the Workbench engine, and the frames rendered with it.
ATTR_KINDS = {"vertex": (1,), "texture": (1,), "object": (1, 12), "material": (1, 12)}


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


def checker_image():
    """An 8 x 8 image of coloured squares, packed into the file as a PNG."""
    img = bpy.data.images.new("Checker", 8, 8, alpha=False)
    px = np.zeros((8, 8, 4), dtype=np.float32)
    for y in range(8):
        for x in range(8):
            px[y, x] = (0.9 if x % 2 else 0.1, 0.8 if y % 2 else 0.2, 0.2 + 0.1 * ((x + y) % 7), 1.0)
    img.pixels.foreach_set(px.reshape(-1))
    img.file_format = "PNG"
    img.pack()
    return img


def textured_material(name, image):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes = m.node_tree.nodes
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = image
    tex.interpolation = "Closest"
    nodes.active = tex
    return m


def paint(ob, kind, domain, scale):
    """A colour attribute whose values follow where each element lies."""
    me = ob.data
    attr = me.color_attributes.new(name="Paint", type=kind, domain=domain)
    n = len(attr.data)
    co = np.zeros(len(me.vertices) * 3, dtype=np.float32)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    if domain == "CORNER":
        verts = np.zeros(len(me.loops), dtype=np.int32)
        me.loops.foreach_get("vertex_index", verts)
        co = co[verts]
    rgba = np.ones((n, 4), dtype=np.float32)
    rgba[:, 0] = 0.5 + 0.5 * np.sin(co[:, 0] * scale)
    rgba[:, 1] = 0.5 + 0.5 * np.sin(co[:, 1] * scale + 2.0)
    rgba[:, 2] = 0.5 + 0.5 * np.sin(co[:, 2] * scale + 4.0)
    attr.data.foreach_set("color", rgba.reshape(-1))


def build_attributes():
    """Meshes that carry colours and UV maps through modifiers, and values that keys animate."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end = 1, 24
    scene.world = bpy.data.worlds.new("World")
    scene.world.color = (0.05, 0.05, 0.05)
    ops = bpy.ops.mesh
    image = checker_image()

    ball = mesh_object("Painted", lambda: ops.primitive_uv_sphere_add(segments=12, ring_count=6, radius=0.6),
                       (-2.6, 0.0, 0.6), (0.5, 0.5, 0.5))
    paint(ball, "BYTE_COLOR", "CORNER", 3.0)
    arr = mesh_object("PaintedArray", lambda: ops.primitive_cube_add(size=0.6), (-1.8, -2.0, 0.3), (0.5, 0.5, 0.5))
    paint(arr, "FLOAT_COLOR", "POINT", 4.0)
    a = arr.modifiers.new("Array", "ARRAY")
    a.count = 3
    a.relative_offset_displace = (1.2, 0.0, 0.0)
    cone = mesh_object("PaintedMirror", lambda: ops.primitive_cone_add(radius1=0.4, depth=0.8, vertices=8),
                       (1.2, -2.0, 0.4), (0.5, 0.5, 0.5))
    paint(cone, "FLOAT_COLOR", "CORNER", 5.0)
    cone.modifiers.new("Mirror", "MIRROR").use_axis = (False, True, False)
    cone.location.y = -1.4
    sub = mesh_object("PaintedSubsurf", lambda: ops.primitive_cube_add(size=0.9), (2.8, 1.8, 0.45), (0.5, 0.5, 0.5))
    paint(sub, "BYTE_COLOR", "CORNER", 3.0)
    s = sub.modifiers.new("Subsurf", "SUBSURF")
    s.levels = s.render_levels = 1

    tex = textured_material("Tex", image)
    tarr = mesh_object("TexturedArray", lambda: ops.primitive_cube_add(size=0.7), (-1.8, 1.6, 0.35), (0.5, 0.5, 0.5))
    tarr.data.materials.clear()
    tarr.data.materials.append(tex)
    t = tarr.modifiers.new("Array", "ARRAY")
    t.count = 2
    t.relative_offset_displace = (1.3, 0.0, 0.0)
    plain = mesh_object("Textured", lambda: ops.primitive_cube_add(size=0.9), (1.0, 1.8, 0.45), (0.5, 0.5, 0.5))
    plain.data.materials.clear()
    plain.data.materials.append(tex)

    # An object colour and a material that keys move.
    cyl = mesh_object("ColorMover", lambda: ops.primitive_cylinder_add(radius=0.4, depth=0.7), (0.0, -0.2, 0.35),
                      (0.5, 0.5, 0.5))
    for frame, color in [(1, (0.9, 0.1, 0.1, 1.0)), (24, (0.1, 0.2, 0.9, 1.0))]:
        cyl.color = color
        cyl.keyframe_insert("color", frame=frame)
    shiny = mesh_object("MaterialMover", lambda: ops.primitive_ico_sphere_add(subdivisions=2, radius=0.45),
                        (2.8, -0.4, 0.45), (0.2, 0.7, 0.3))
    m = shiny.data.materials[0]
    for frame, color, rough, metal in [(1, (0.2, 0.7, 0.3, 1.0), 0.2, 0.0), (24, (0.9, 0.6, 0.1, 1.0), 0.8, 1.0)]:
        m.diffuse_color, m.roughness, m.metallic = color, rough, metal
        for path in ("diffuse_color", "roughness", "metallic"):
            m.keyframe_insert(path, frame=frame)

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
    scene.frame_set(1)
    return scene


def finish_scene(scene):
    """Camera and Workbench settings of the scenes above."""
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
    scene.frame_set(1)


def build_materials():
    """Meshes whose slots the evaluated data decides."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end = 1, 24
    scene.world = bpy.data.worlds.new("World")
    scene.world.color = (0.05, 0.05, 0.05)
    ops = bpy.ops.mesh

    # A cube with a sphere cut out of one corner; the faces the sphere made keep the sphere's material.
    cube = mesh_object("Cube", lambda: ops.primitive_cube_add(size=1.3), (-2.4, 0.0, 0.65), (0.8, 0.2, 0.2))
    operand = mesh_object("Operand", lambda: ops.primitive_uv_sphere_add(segments=16, ring_count=8, radius=0.55),
                          (-2.0, -0.4, 1.1), (0.2, 0.3, 0.9))
    operand.hide_render = True
    b = cube.modifiers.new("Boolean", "BOOLEAN")
    b.operation, b.object, b.solver, b.material_mode = "DIFFERENCE", operand, "EXACT", "TRANSFER"

    # The same with the faces told apart by index, which brings the cube's own materials only.
    index = mesh_object("Index", lambda: ops.primitive_cube_add(size=1.3), (-2.4, 2.6, 0.65), (0.8, 0.5, 0.1))
    cutter = mesh_object("Cutter", lambda: ops.primitive_uv_sphere_add(segments=16, ring_count=8, radius=0.55),
                         (-2.0, 2.2, 1.1), (0.1, 0.8, 0.8))
    cutter.hide_render = True
    b = index.modifiers.new("Boolean", "BOOLEAN")
    b.operation, b.object, b.solver, b.material_mode = "DIFFERENCE", cutter, "EXACT", "INDEX"

    # A slot the object overrides, and one it overrides with no material (the data's shows).
    over = mesh_object("Override", lambda: ops.primitive_cube_add(size=0.9), (0.4, -1.2, 0.45), (0.3, 0.7, 0.3))
    over.material_slots[0].link = "OBJECT"
    over.material_slots[0].material = material("Yellow", (0.9, 0.8, 0.1))
    empty = mesh_object("OverrideEmpty", lambda: ops.primitive_cube_add(size=0.9), (1.8, -1.2, 0.45), (0.2, 0.6, 0.7))
    empty.material_slots[0].link = "OBJECT"
    empty.material_slots[0].material = None

    mesh_object("Floor", lambda: ops.primitive_plane_add(size=9.0), (0.0, 0.0, 0.0), (0.4, 0.4, 0.4))
    finish_scene(scene)
    return scene


def build_slots(out):
    """Legacy curves, a metaball and a volume with materials, and what Blender says their slots are."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    red, green = material("Red", (0.8, 0.2, 0.2)), material("Green", (0.2, 0.7, 0.3))
    blue, yellow = material("Blue", (0.2, 0.3, 0.9)), material("Yellow", (0.9, 0.8, 0.1))

    def link(name, data):
        ob = bpy.data.objects.new(name, data)
        scene.collection.objects.link(ob)
        return ob

    def curve(name):
        cu = bpy.data.curves.new(name, "CURVE")
        sp = cu.splines.new("POLY")
        sp.points.add(2)
        for point, co in zip(sp.points, [(0, 0, 0, 1), (1, 0, 1, 1), (2, 0, 0, 1)]):
            point.co = co
        return cu

    two = curve("Two")
    two.materials.append(red)
    two.materials.append(green)
    link("CurveTwo", two)
    over = curve("Over")
    over.materials.append(red)
    over.materials.append(green)
    ob = link("CurveOverride", over)
    ob.material_slots[0].link = "OBJECT"
    ob.material_slots[0].material = yellow
    hole = curve("Hole")
    hole.materials.append(blue)
    ob = link("CurveOverrideEmpty", hole)
    ob.material_slots[0].link = "OBJECT"
    ob.material_slots[0].material = None
    surface = bpy.data.curves.new("Surf", "SURFACE")
    surface.materials.append(green)
    link("Surface", surface)
    ball = bpy.data.metaballs.new("Ball")
    ball.elements.new()
    ball.materials.append(blue)
    link("Meta", ball)
    link("MetaTwo", ball)
    vol = bpy.data.volumes.new("Vol")
    vol.materials.append(yellow)
    link("Volume", vol)
    bare = bpy.data.volumes.new("Bare")
    link("VolumeNone", bare)
    # Meshes for the Boolean modes as well.
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    cube = bpy.context.active_object
    cube.name = "Cube"
    cube.data.materials.append(red)
    bpy.ops.mesh.primitive_uv_sphere_add(radius=0.6, location=(0.3, 0.3, 0.3))
    sph = bpy.context.active_object
    sph.name = "Sphere"
    sph.data.materials.append(blue)
    sph.data.materials.append(green)
    b = cube.modifiers.new("Boolean", "BOOLEAN")
    b.operation, b.object, b.solver, b.material_mode = "DIFFERENCE", sph, "EXACT", "TRANSFER"
    scene.frame_set(1)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_slots.blend"), compress=True)
    graph = bpy.context.evaluated_depsgraph_get()
    slots = {}
    for ob in scene.objects:
        ev = ob.evaluated_get(graph)
        slots[ob.name] = [s.material.name if s.material else None for s in ev.material_slots]
    with open(os.path.join(out, "v503_graph_slots.json"), "w") as f:
        json.dump(slots, f, indent=1, sort_keys=True)


def build_boneshape(out):
    """A bone drawn as an object shape that follows another bone; what Blender posed them with."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end = 1, 24
    shape = mesh_object("Shape", lambda: bpy.ops.mesh.primitive_cube_add(size=0.5), (0, 0, 0), (0.5, 0.5, 0.5))
    arm = bpy.data.armatures.new("Rig")
    rig = bpy.data.objects.new("Rig", arm)
    scene.collection.objects.link(rig)
    rig.location = (0.5, 0.0, 0.0)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, head, tail in [("A", (0, 0, 0), (0, 0, 1.0)), ("B", (1.0, 0, 0), (1.0, 0, 0.6)),
                             ("C", (2.0, 0, 0), (2.0, 0, 1.4))]:
        bone = arm.edit_bones.new(name)
        bone.head, bone.tail = head, tail
    bpy.ops.object.mode_set(mode="OBJECT")
    pose = rig.pose.bones
    pose["B"].custom_shape = shape
    pose["B"].custom_shape_transform = pose["A"]
    pose["B"].custom_shape_translation = (0.1, 0.2, 0.3)
    pose["B"].custom_shape_rotation_euler = (0.3, 0.0, 0.5)
    pose["B"].custom_shape_scale_xyz = (1.0, 2.0, 0.5)
    pose["C"].custom_shape = shape
    for frame, angle in [(1, 0.0), (12, 50.0), (24, -30.0)]:
        pose["A"].rotation_mode = "XYZ"
        pose["A"].rotation_euler = (math.radians(angle), 0.0, math.radians(angle) * 0.5)
        pose["A"].keyframe_insert("rotation_euler", frame=frame)
        pose["B"].rotation_mode = "XYZ"
        pose["B"].rotation_euler = (0.0, math.radians(-angle), 0.0)
        pose["B"].keyframe_insert("rotation_euler", frame=frame)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_boneshape.blend"), compress=True)
    # overlay_armature.cc, draw_bone_update_disp_matrix_custom_shape: the shape of B is placed by the
    # pose of A (`custom_tx`), then translated, turned and scaled by the length of B.
    expected = {}
    for frame in (1, 12, 24):
        scene.frame_set(frame)
        bpy.context.view_layer.update()
        pb = pose["B"]
        pose_mats = {n: [list(r) for r in pose[n].matrix] for n in ("A", "B", "C")}
        import mathutils

        length = pb.bone.length
        mat = pose["A"].matrix.copy()
        mat = mat @ mathutils.Matrix.Translation(pb.custom_shape_translation)
        mat = mat @ mathutils.Euler(pb.custom_shape_rotation_euler, "XYZ").to_matrix().to_4x4()
        scale = [v * length for v in pb.custom_shape_scale_xyz]
        mat = mat @ mathutils.Matrix.Diagonal((*scale, 1.0))
        expected[str(frame)] = {"pose_mat": pose_mats, "shape_matrix": [list(r) for r in mat], "length": length}
    with open(os.path.join(out, "v503_graph_boneshape.json"), "w") as f:
        json.dump(expected, f, indent=1)


def curve_object(name, make, color, **settings):
    """The curve or surface the operator `make` adds, with a material and the curve settings given."""
    make()
    ob = bpy.context.object
    ob.name = ob.data.name = name
    for key, value in settings.items():
        setattr(ob.data, key, value)
    ob.data.materials.append(material(name, color))
    return ob


def build_curves():
    """Legacy curves and surfaces, which the graph evaluates to meshes (BKE_displist_make_curveTypes): a beveled
    ring, a filled and extruded disc, a NURBS sphere, a curve shaped by a bevel and a taper object, and a curve of
    lines alone (the Workbench engine draws nothing of it)."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("World")
    scene.world.color = (0.05, 0.05, 0.05)
    ops, srf = bpy.ops.curve, bpy.ops.surface
    curve_object("Ring", lambda: ops.primitive_bezier_circle_add(radius=1.0, location=(-2.2, 0.0, 0.6)),
                 (0.8, 0.2, 0.2), bevel_depth=0.2, bevel_resolution=3, resolution_u=8)
    curve_object("Disc", lambda: ops.primitive_bezier_circle_add(radius=0.9, location=(0.3, -2.0, 0.5)),
                 (0.2, 0.6, 0.3), dimensions="2D", fill_mode="BOTH", extrude=0.25)
    curve_object("Sphere", lambda: srf.primitive_nurbs_surface_sphere_add(radius=0.8, location=(1.8, 1.2, 0.9)),
                 (0.2, 0.4, 0.9), resolution_u=6, resolution_v=6)
    profile = curve_object("Profile", lambda: ops.primitive_bezier_circle_add(radius=0.25, location=(0, 0, -5)),
                           (0.5, 0.5, 0.5))
    taper = curve_object("Taper", lambda: ops.primitive_bezier_curve_add(location=(0, 0, -6)), (0.5, 0.5, 0.5))
    profile.hide_render = taper.hide_render = True
    curve_object("Shaped", lambda: ops.primitive_bezier_curve_add(radius=1.4, location=(-0.6, 2.4, 0.7)),
                 (0.9, 0.7, 0.1), bevel_mode="OBJECT", bevel_object=profile, taper_object=taper)
    curve_object("Wire", lambda: ops.primitive_bezier_curve_add(radius=1.0, location=(2.6, -1.6, 0.4)),
                 (0.9, 0.9, 0.9))
    mesh_object("Floor", lambda: bpy.ops.mesh.primitive_plane_add(size=9.0), (0.0, 0.0, 0.0), (0.4, 0.4, 0.4))
    finish_scene(scene)
    return scene


def metaball_object(name, elements, location, color=None, rotation=(0.0, 0.0, 0.0), scale=(1.0, 1.0, 1.0), **settings):
    """A metaball object with its own data: `elements` are (type, co, radius, {attribute: value}); a material only
    where `color` is given (the basis object's is the one drawn)."""
    mb = bpy.data.metaballs.new(name)
    ob = bpy.data.objects.new(name, mb)
    bpy.context.scene.collection.objects.link(ob)
    ob.location, ob.rotation_euler, ob.scale = location, rotation, scale
    for kind, co, radius, extra in elements:
        el = mb.elements.new(type=kind)
        el.co, el.radius = co, radius
        for key, value in extra.items():
            setattr(el, key, value)
    for key, value in settings.items():
        setattr(mb, key, value)
    if color is not None:
        mb.materials.append(material(name, color))
    return ob


def build_metaballs():
    """Two metaball families (BKE_mball_polygonize): "Blob" gathers the elements of Blob.001 and Blob.002 (a
    rotated, scaled cube, an ellipsoid, a negative ball, a hidden ball); "Drop" has a capsule and a rotated
    plane. Viewport and render resolutions differ."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("World")
    scene.world.color = (0.05, 0.05, 0.05)
    metaball_object("Blob", [("BALL", (0.0, 0.0, 0.0), 0.9, {}),
                             ("BALL", (0.8, 0.3, 0.2), 0.7, {"stiffness": 3.0}),
                             ("BALL", (0.3, -0.5, 0.6), 0.5, {"use_negative": True}),
                             ("BALL", (-2.0, 0.0, 0.0), 0.6, {"hide": True})],
                    (-1.4, 0.2, 0.9), (0.8, 0.3, 0.2), resolution=0.3, render_resolution=0.2, threshold=0.6)
    metaball_object("Blob.001", [("CUBE", (0.0, 0.0, 0.0), 0.5, {"size_x": 0.4, "size_y": 0.2, "size_z": 0.3})],
                    (-0.5, 1.0, 0.8), None, rotation=(0.3, 0.2, 0.7), scale=(1.2, 0.9, 1.0))
    metaball_object("Blob.002", [("ELLIPSOID", (0.0, 0.0, 0.0), 0.6, {"size_x": 1.5, "size_y": 0.7, "size_z": 0.9})],
                    (-1.8, -1.0, 1.0), None)
    metaball_object("Drop", [("CAPSULE", (0.0, 0.0, 0.0), 0.5, {"size_x": 0.8}),
                             ("PLANE", (0.4, 0.0, 0.5), 0.4, {"size_x": 0.5, "size_y": 0.3,
                                                             "rotation": (0.92, 0.2, 0.3, 0.1)})],
                    (1.6, -1.2, 0.7), (0.2, 0.5, 0.9), rotation=(0.0, 0.0, 0.5), resolution=0.25, render_resolution=0.15,
                    threshold=0.4)
    mesh_object("Floor", lambda: bpy.ops.mesh.primitive_plane_add(size=9.0), (0.0, 0.0, 0.0), (0.4, 0.4, 0.4))
    finish_scene(scene)
    return scene

def main():
    out = sys.argv[sys.argv.index("--") + 1]
    if sys.argv[-1] == "metaballs":
        # Only the metaballs' file and picture (the rest stays as it is).
        scene = build_metaballs()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_metaballs.blend"), compress=True)
        render(scene, out, 1, "v503_graph_metaballs")
        print("GRAPHPIC done")
        return
    if sys.argv[-1] == "curves":
        # Only the curves' file and picture (the rest stays as it is).
        scene = build_curves()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_curves.blend"), compress=True)
        render(scene, out, 1, "v503_graph_curves")
        print("GRAPHPIC done")
        return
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
    scene = build_attributes()
    for kind, frames in ATTR_KINDS.items():
        scene.display.shading.color_type = kind.upper()
        scene.frame_set(1)
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_attrs_%s.blend" % kind), compress=True)
        for frame in frames:
            render(scene, out, frame, "v503_graph_attrs_%s" % kind)
    build_boneshape(out)
    scene = build_materials()
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "v503_graph_materials.blend"), compress=True)
    render(scene, out, 1, "v503_graph_materials")
    build_slots(out)
    print("GRAPHPIC done")


main()
