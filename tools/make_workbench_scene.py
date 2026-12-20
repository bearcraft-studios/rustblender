# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""The test scene of the solid mode (Workbench), made in a real Blender.

    blender -b --factory-startup --python-exit-code 1 --python make_workbench_scene.py -- OUT.blend

One small scene holds what the modes treat differently: smooth, flat, sharp-edged and mirrored
meshes, two material slots, metal, a see-through material, vertex colours, a packed texture,
object colours, an "in front" object, one that casts no shadow, an open (non-manifold) mesh,
loose edges, a point cloud, curves of every type and a camera with depth of field. Nothing in it comes from a user.
"""

import math
import sys

import bpy

OUT = sys.argv[sys.argv.index("--") + 1]

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
col = scene.collection


def material(name, color, metallic=0.0, roughness=0.4, alpha=1.0):
    m = bpy.data.materials.new(name)
    m.diffuse_color = (*color, alpha)
    m.metallic = metallic
    m.roughness = roughness
    return m


red = material("red", (0.8, 0.05, 0.03))
grey = material("grey", (0.8, 0.8, 0.8))
gold = material("gold", (0.9, 0.55, 0.1), 1.0, 0.2)
blue = material("blue", (0.05, 0.1, 0.7), 0.3, 0.6)
glass = material("glass", (0.2, 0.7, 0.5), 0.0, 0.1, 0.35)


def finish(name, loc, rot=(0, 0, 0), scale=(1, 1, 1), mats=(grey,), color=(1, 1, 1, 1)):
    ob = bpy.context.object
    ob.name = name
    ob.data.name = name
    ob.location = loc
    ob.rotation_euler = rot
    ob.scale = scale
    for m in mats:
        ob.data.materials.append(m)
    ob.color = color
    return ob


# Ground: a plain grid, flat.
bpy.ops.mesh.primitive_grid_add(x_subdivisions=8, y_subdivisions=8, size=12)
finish("ground", (0, 0, 0), color=(0.4, 0.5, 0.6, 1))

# A cube with two materials.
bpy.ops.mesh.primitive_cube_add(size=1.6)
cube = finish("cube", (-2.4, 0.2, 0.81), (0, 0, 0.5), mats=(red, blue), color=(0.9, 0.2, 0.2, 1))
for p in cube.data.polygons:
    p.material_index = p.index % 2

# Suzanne, smooth, no subdivision.
bpy.ops.mesh.primitive_monkey_add(size=2.0)
monkey = finish("monkey", (0.1, 0.3, 1.05), (-0.5, 0.1, 0.35), mats=(grey,), color=(0.2, 0.8, 0.3, 1))
monkey.data.shade_smooth()

# A metal torus, smooth.
bpy.ops.mesh.primitive_torus_add(major_radius=0.8, minor_radius=0.3, major_segments=48, minor_segments=16)
torus = finish("torus", (2.5, 0.4, 1.1), (1.1, 0.3, 0.0), mats=(gold,), color=(0.9, 0.9, 0.1, 1))
torus.data.shade_smooth()

# A cylinder with sharp edges (corner normals) and a vertex colour per corner.
bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.5, depth=1.4)
cyl = finish("cylinder", (1.2, -2.0, 0.71), mats=(grey,), color=(0.6, 0.3, 0.9, 1))
cyl.data.shade_smooth()
cyl.data.set_sharp_from_angle(angle=math.radians(40))
ca = cyl.data.color_attributes.new("Color", "BYTE_COLOR", "CORNER")
for i, d in enumerate(ca.data):
    d.color = ((i * 37 % 100) / 100.0, (i * 59 % 100) / 100.0, (i * 83 % 100) / 100.0, 1.0)

# A mirrored (negatively scaled) sphere with vertex colours per vertex, as floats.
bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12, radius=0.55)
sph = finish("sphere", (-1.2, -2.1, 0.56), scale=(-1, 1, 1), mats=(blue,), color=(0.1, 0.4, 0.9, 1))
sph.data.shade_smooth()
ca = sph.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
for v, d in zip(sph.data.vertices, ca.data):
    d.color = (v.co.x + 0.5, v.co.y + 0.5, v.co.z + 0.5, 1.0)

# A textured box: a small packed image through an Image Texture node.
img = bpy.data.images.new("checker", 32, 32, alpha=True)
px = []
for y in range(32):
    for x in range(32):
        on = (x // 4 + y // 4) % 2
        px += [0.9 if on else 0.1, x / 31.0, y / 31.0, 1.0]
img.pixels[:] = px
img.file_format = "PNG"
img.pack()
tex = material("textured", (0.5, 0.5, 0.5))
tex.use_nodes = True
node = tex.node_tree.nodes.new("ShaderNodeTexImage")
node.image = img
tex.node_tree.nodes.active = node
bpy.ops.mesh.primitive_cube_add(size=1.0)
finish("textured box", (0.0, -2.6, 0.51), (0, 0, 0.3), mats=(tex,), color=(1, 0.5, 0, 1))

# An open tube (non-manifold): no caps.
bpy.ops.mesh.primitive_cylinder_add(vertices=16, radius=0.45, depth=1.2, end_fill_type="NOTHING")
finish("open tube", (3.3, -1.7, 0.75), (0.5, 0.3, 0), mats=(red,), color=(0.3, 0.9, 0.9, 1))

# Casts no shadow.
bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=0.3)
ns = finish("no shadow", (1.35, 0.2, 2.2), mats=(grey,), color=(0.5, 0.5, 0.5, 1))
ns.display.show_shadows = False

# See-through.
bpy.ops.mesh.primitive_cube_add(size=1.0)
finish("glass", (2.2, -2.9, 0.6), (0.2, 0.4, 0.1), mats=(glass,), color=(1, 1, 1, 0.4))

# Drawn in front, behind the cube.
bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=0.45)
inf = finish("in front", (-2.8, 2.0, 0.6), mats=(blue,), color=(1, 0, 1, 1))
inf.show_in_front = True

# A point cloud: a helix with growing points.
pc = bpy.data.pointclouds.new("points")
pc.resize(40)
pos = pc.attributes["position"]
rad = pc.attributes.get("radius") or pc.attributes.new("radius", "FLOAT", "POINT")
for i in range(40):
    a = i * 0.5
    pos.data[i].vector = (0.35 * math.cos(a), 0.35 * math.sin(a), i * 0.03)
    rad.data[i].value = 0.02 + i * 0.0015
pc.materials.append(red)
po = bpy.data.objects.new("points", pc)
po.location = (-0.35, -3.6, 0.1)
po.color = (0.9, 0.7, 0.1, 1)
col.objects.link(po)

# Curves of every type, open and then closed, with the settings each type has.
cu = bpy.data.hair_curves.new("curves")
kinds = ["CATMULL_ROM", "POLY", "BEZIER", "NURBS", "NURBS"]
n = len(kinds) * 2
cu.add_curves([6] * n)
add = lambda name, kind, domain: cu.attributes.new(name, kind, domain).data
cyclic, resolution = add("cyclic", "BOOLEAN", "CURVE"), add("resolution", "INT", "CURVE")
order, knots = add("nurbs_order", "INT8", "CURVE"), add("knots_mode", "INT8", "CURVE")
weight = add("nurbs_weight", "FLOAT", "POINT")
left, right = add("handle_left", "FLOAT_VECTOR", "POINT"), add("handle_right", "FLOAT_VECTOR", "POINT")
type_left, type_right = add("handle_type_left", "INT8", "POINT"), add("handle_type_right", "INT8", "POINT")
for c in range(n):
    for i in range(6):
        a = i * 1.2 + c
        x, y, z = c * 0.21 + 0.13 * math.cos(a), 0.13 * math.sin(a), 0.1 + i * 0.16
        k = c * 6 + i
        cu.points[k].position = (x, y, z)
        cu.points[k].radius = 0.03 - i * 0.003
        weight[k].value = 1.0 + (i % 3)
        left[k].vector, right[k].vector = (x - 0.06, y, z - 0.05), (x + 0.06, y, z + 0.05)
        # Free handles, and vector ones (a straight segment) between the third and fourth points.
        type_right[k].value = 2 if i == 2 else 0
        type_left[k].value = 2 if i == 3 else 0
    resolution[c].value = 5
    order[c].value = 4 if c % 2 else 3
    knots[c].value = c % 3
    cyclic[c].value = c >= len(kinds)
cu.materials.append(gold)
for c, kind in enumerate(kinds * 2):
    cu.set_types(type=kind, indices=[c])
co = bpy.data.objects.new("curves", cu)
co.location = (-2.95, -2.95, 0.02)
col.objects.link(co)

# A few loose edges (they have no surface, so the solid mode draws nothing of them).
me = bpy.data.meshes.new("loose")
me.from_pydata([(0, 0, 0), (0.5, 0, 0), (0.5, 0.5, 0.5)], [(0, 1), (1, 2)], [])
lo = bpy.data.objects.new("loose", me)
lo.location = (0, 2.5, 1)
col.objects.link(lo)

cam = bpy.data.cameras.new("camera")
cam.lens = 42
cam.clip_start = 0.1
cam.clip_end = 100.0
cam.dof.use_dof = True
cam.dof.focus_distance = 8.5
cam.dof.aperture_fstop = 0.1
co = bpy.data.objects.new("camera", cam)
co.location = (2.2, -8.6, 4.4)
co.rotation_euler = (1.13, 0.0, 0.22)
col.objects.link(co)
scene.camera = co

world = bpy.data.worlds.new("world")
world.color = (0.05, 0.06, 0.08)
scene.world = world

bpy.ops.object.select_all(action="DESELECT")
bpy.ops.wm.save_as_mainfile(filepath=OUT, compress=True, check_existing=False)
