# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What tests/data/setters_steps.py leaves in Blender, and the file it starts from.

    blender -b --factory-startup --python-exit-code 1 --python setters_reference.py -- OUT.blend OUT.json

It only runs with all folders neutral, as the top of make_test_blends.py says.
"""

import json
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import neutral_folders  # noqa: E402

out, results = sys.argv[sys.argv.index("--") + 1:]
neutral_folders.check(out)
scene = bpy.context.scene
arm = bpy.data.armatures.new("Rig")
rig = bpy.data.objects.new("Rig", arm)
scene.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
bone = arm.edit_bones.new("Bone")
bone.tail = (0, 0, 1)
bpy.ops.object.mode_set(mode="OBJECT")
other = bpy.data.objects["Cube"]
other.name = "Other"
mesh = bpy.data.objects.new("Mesh", other.data)
scene.collection.objects.link(mesh)
mesh.vertex_groups.new(name="Group")
modifiers = (("A", "SIMPLE_DEFORM", "angle"), ("B", "SMOOTH", "factor"), ("C", "CAST", "factor"),
             ("D", "WAVE", "speed"), ("E", "SOLIDIFY", "thickness"))
for name, kind, prop in modifiers:
    mesh.modifiers.new(name, kind)
    mesh.keyframe_insert(f'modifiers["{name}"].{prop}')
for name, kind in (("A", "SUBSURF"), ("M", "MULTIRES"), ("B", "MIRROR"), ("S", "SMOOTH")):
    other.modifiers.new(name, kind)
other.keyframe_insert('modifiers["S"].factor')
for name, kind in (("Track", "TRACK_TO"), ("Limit", "LIMIT_LOCATION")):
    mesh.constraints.new(kind).name = name
    mesh.keyframe_insert(f'constraints["{name}"].influence')
for name, kind in (("Copy", "COPY_LOCATION"), ("Moved", "LIMIT_ROTATION")):
    rig.pose.bones["Bone"].constraints.new(kind).name = name
    rig.keyframe_insert(f'pose.bones["Bone"].constraints["{name}"].influence')


def driver(ob, path, target, target_path):
    var = ob.driver_add(path).driver.variables.new()
    var.targets[0].id, var.targets[0].data_path = target, target_path


driver(mesh, 'modifiers["B"].iterations', mesh, 'modifiers["A"].angle')
driver(mesh, 'modifiers["C"].size', other, 'modifiers["A"].levels')
driver(other, 'modifiers["A"].levels', mesh, 'modifiers["B"].factor')
driver(other, 'modifiers["S"].iterations', rig, 'pose.bones["Bone"].constraints["Copy"].influence')
driver(rig, "show_name", mesh, 'constraints["Limit"].influence')
strip = scene.sequence_editor_create().strips.new_effect("Color", "COLOR", 1, 1, length=20)
for name, kind in (("One", "CURVES"), ("Two", "WHITE_BALANCE"), ("Three", "HUE_CORRECT")):
    strip.modifiers.new(name, kind)
bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out), compress=True, relative_remap=False)

names = {}
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../tests/data/setters_steps.py"), encoding="utf-8") as f:
    exec(compile(f.read(), "setters_steps.py", "exec"), names)
told = []
for step in names["steps"]:
    names["log"].clear()
    step()
    names["state"]()
    told.append([step.__name__, [repr(x) for x in names["log"]]])
with open(results, "w", encoding="utf-8", newline="\n") as f:
    f.write("[\n" + ",\n".join(json.dumps(s, ensure_ascii=False) for s in told) + "\n]\n")
