# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later
"""Makes a small file with cases the bigger ones lack, and prints what the original reads of them,
for tests/edges.rs:

    blender.exe -b --factory-startup --python make_edges.py -- OUT.blend
"""
import bpy
import sys

out = sys.argv[sys.argv.index("--") + 1]
D = bpy.data
for group in (D.objects, D.meshes, D.materials, D.cameras, D.lights):
    for x in list(group):
        group.remove(x)
D.batch_remove([w for w in D.workspaces if w != bpy.context.window.workspace])
scene = bpy.context.scene

me = D.meshes.new("Mesh")
me.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0)], [], [(0, 1, 2)])
me.attributes.new("four", "FLOAT4", "POINT")
me.attributes.new("after", "FLOAT", "FACE")
me.attributes["four"].data[1].vector = (1, 2, 3, 4)
ob = D.objects.new("Object", me)
scene.collection.objects.link(ob)
ma = D.materials.new("Material")
ma.use_nodes = True
me.materials.append(ma)
for name in "ABC":
    ob.modifiers.new(name, "PARTICLE_SYSTEM")

rig = D.objects.new("Rig", D.armatures.new("Armature"))
scene.collection.objects.link(rig)
for name, target in (("to armature", rig), ("to mesh", ob), ("to nothing", None)):
    con = ob.constraints.new("ARMATURE")
    con.name = name
    con.targets.new().target = target


def items(con):
    prop = con.bl_rna.properties["target_space"]
    ids = []
    for i in ("WORLD", "CUSTOM", "POSE", "LOCAL_WITH_PARENT", "LOCAL", "LOCAL_OWNER_ORIENT"):
        try:
            con.target_space = i
            ids.append(i)
        except TypeError:
            pass
    con.target_space = prop.default
    return ids


for con in ob.constraints:
    print("EDGE", con.name, items(con))
print("EDGE attributes", [(a.name, a.bl_rna.identifier, a.data_type, len(a.data)) for a in me.attributes])
print("EDGE four", tuple(me.attributes["four"].data[1].vector))
for x in (ma, ma.node_tree, scene, scene.collection, me):
    print("EDGE name of", x.bl_rna.identifier, "read only:", x.is_property_readonly("name"))
print("EDGE particles", ob.particle_systems.active_index)
bpy.ops.wm.save_as_mainfile(filepath=out, compress=True)
