# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What tests/data/index_steps.py leaves in Blender, and the file it starts from.

    blender -b --factory-startup --python-exit-code 1 --python index_steps_reference.py -- OUT.blend OUT.json

It only runs with all folders neutral, as the top of make_test_blends.py says.
"""

import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import neutral_folders  # noqa: E402
import steps  # noqa: E402

out, results = sys.argv[sys.argv.index("--") + 1:]
neutral_folders.check(out)
scene = bpy.context.scene
layer = bpy.context.view_layer
cube = bpy.data.objects["Cube"]
mesh = cube.data
for name in ("Second", "Third"):
    mesh.uv_layers.new(name=name)
mesh.uv_layers["Second"].pin_ensure()
for name, kind, domain in (("a", "FLOAT", "POINT"), ("b", "INT", "FACE"), ("Col", "BYTE_COLOR", "CORNER"),
                           ("Paint", "FLOAT_COLOR", "POINT"), ("Last", "BYTE_COLOR", "CORNER")):
    mesh.attributes.new(name, kind, domain)

arm = bpy.data.armatures.new("Rig")
rig = bpy.data.objects.new("Rig", arm)
scene.collection.objects.link(rig)
for name in ("One", "Two", "Three"):
    arm.collections.new(name)
arm.collections.active_index = 1
arm.collections["Two"].keyframe_insert("is_visible") if hasattr(arm.collections["Two"], "keyframe_insert") else None

for name in ("Depth", "Mask", "Glow"):
    layer.aovs.add().name = name
for name in ("Key", "Fill", "Rim"):
    layer.lightgroups.add(name=name)
cube.lightgroup = "Fill"
bpy.data.objects["Light"].lightgroup = "Rim"
scene.world.lightgroup = "Fill"
for name in ("Lines", "Edges"):
    layer.freestyle_settings.linesets.new(name)

for name in ("First", "Other", "More"):
    cube.modifiers.new(name, "PARTICLE_SYSTEM")
dots = cube.particle_systems[0]
layer.objects.active = cube
for _ in range(3):
    bpy.ops.particle.new_target()
part = cube.particle_systems.active.settings
part.physics_type = "BOIDS"
part.boids.states[0].rules[0].name = "Rule"
some = bpy.data.collections.new("Some")
for name in ("Camera", "Light", "Rig"):
    some.objects.link(bpy.data.objects[name])
part.render_type = "COLLECTION"
part.instance_collection = some
part.use_collection_count = True
bpy.context.evaluated_depsgraph_get().update()

plane = bpy.data.objects.new("Cloth", bpy.data.meshes.new("Cloth"))
scene.collection.objects.link(plane)
cloth = plane.modifiers.new("Cloth", "CLOTH")
for _ in range(2):
    with bpy.context.temp_override(point_cache=cloth.point_cache, object=plane):
        bpy.ops.ptcache.add()

image = bpy.data.images.new("Tiles", 8, 8, tiled=True)
for n in (1002, 1003):
    image.tiles.new(n)
slots = bpy.data.images.new("Slots", 8, 8)
for n in ("A", "B", "C"):
    slots.render_slots.new(name=n)

text = bpy.data.texts.new("Text")
text.write("one\ntwo\nthree\nfour")

tree = bpy.data.node_groups.new("Group", "GeometryNodeTree")
for name in ("In", "Out"):
    tree.interface.new_socket(name, in_out="INPUT" if name == "In" else "OUTPUT", socket_type="NodeSocketFloat")
panel = tree.interface.new_panel("Panel")
tree.interface.new_socket("Inner", in_out="INPUT", socket_type="NodeSocketFloat", parent=panel)
tree.interface.new_socket("After", in_out="INPUT", socket_type="NodeSocketFloat")

notes = bpy.data.annotations.new("Notes") if hasattr(bpy.data, "annotations") else bpy.data.grease_pencils.new("Notes")
for name in ("N1", "N2", "N3"):
    notes.layers.new(name)
scene.annotation = notes if hasattr(scene, "annotation") else None

hair = bpy.data.hair_curves.new("Hair")
points = bpy.data.pointclouds.new("Points")
for data in (hair, points):
    for name in ("p", "q"):
        data.attributes.new(name, "FLOAT", "POINT")
    data.use_fake_user = True

for name in ("Basis", "Smile", "Frown", "Blink"):
    cube.shape_key_add(name=name)
mesh.shape_keys.key_blocks["Smile"].keyframe_insert("value")
cube.show_name = True
for data in (image, slots, text, tree, notes):
    data.use_fake_user = True
bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out), compress=True, relative_remap=False)
steps.run("index_steps", results)
