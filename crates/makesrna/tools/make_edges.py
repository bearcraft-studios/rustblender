# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later
"""Makes a small file with cases the bigger ones lack, and prints what the original reads of them,
for tests/edges.rs:

    blender.exe -b --factory-startup --python make_edges.py -- OUT.blend
"""
import bpy
import sys
from mathutils import Vector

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


# Splines as they were, and the same after the original changed their order: what it makes of the
# knots is the answer.
KINDS = (
    (6, 4, 3, ()),
    (6, 4, 3, ("use_endpoint_u",)),
    (6, 4, 3, ("use_cyclic_u",)),
    (6, 4, 3, ("use_bezier_u", "use_endpoint_u")),
    (6, 4, 3, ("use_bezier_u", "use_cyclic_u")),
    (5, 4, 3, ("use_bezier_u", "use_cyclic_u")),
    (6, 3, 4, ("use_bezier_u",)),
    (6, 4, 5, ("use_endpoint_u", "use_cyclic_u")),
    (3, 2, 6, ()),
)
for name in ("Before", "After"):
    cu = D.curves.new(name, "CURVE")
    scene.collection.objects.link(D.objects.new(name, cu))
    for n, order, then, flags in KINDS:
        s = cu.splines.new("NURBS")
        s.points.add(n - 1)
        s.order_u = order
        for f in flags:
            setattr(s, f, True)
        if name == "After":
            s.order_u = then
            s.order_v = 5

# Two groups of meta-balls: in the second the original was told to change the settings of one.
for group in ("Fam", "Gam"):
    for name in (".001", ".003", "ous", ""):
        mb = D.metaballs.new(group + name)
        mb.resolution = 0.5
        scene.collection.objects.link(D.objects.new(group + name, mb))
    scene.collection.objects.link(D.objects.new(group + ".002", me))
mb = D.metaballs["Gam.001"]
mb.resolution = 0.25
mb.threshold = 0.3
mb.update_method = "NEVER"
print("EDGE meta-balls", [(o.name, o.data.threshold, o.data.resolution) for o in D.objects if o.type == "META"])

# Normals of every kind, with the original's answers in attributes beside them.
box = [(x, y, z * (1 + x / 3)) for x in (0, 1) for y in (0, 1) for z in (0, 1)]
sides = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4)]


def vector(i):
    return Vector((1 + i % 3, i % 5 - 2, 1 - i % 2)).normalized()


for kind in ("SMOOTH", "FLAT", "MIXED", "SPLIT", "POINT", "FACE", "CORNER", "EDGE"):
    m = D.meshes.new("Normals " + kind)
    m.from_pydata(box, [], sides)
    for i, f in enumerate(m.polygons):
        f.use_smooth = kind != "FLAT" and (kind != "MIXED" or i != 2)
    if kind in ("MIXED", "SPLIT"):
        m.edges[1].use_edge_sharp = True
    if kind == "SPLIT":
        m.normals_split_custom_set([vector(i) for i in range(len(m.loops))])
    elif kind in ("POINT", "FACE", "CORNER", "EDGE"):
        a = m.attributes.new("custom_normal", "FLOAT_VECTOR", kind)
        for i, d in enumerate(a.data):
            d.vector = vector(i)
    m.update()
    answers = {
        "POINT": [tuple(v.normal) for v in m.vertices],
        "CORNER": [tuple(c.normal) for c in m.loops],
    }
    for domain, values in answers.items():
        a = m.attributes.new("answer " + domain, "FLOAT_VECTOR", domain)
        for d, v in zip(a.data, values):
            d.vector = v
    m.use_fake_user = True
    a = m.attributes.get("custom_normal")
    print("EDGE normals", kind, a and (a.domain, a.data_type), answers["POINT"][0], answers["CORNER"][0])

# The labels of sockets that follow from their node's settings.
MATH = ("ADD", "POWER", "DEGREES", "RADIANS", "WRAP", "MULTIPLY_ADD", "LESS_THAN", "GREATER_THAN", "PINGPONG", "SNAP",
        "LOGARITHM", "COMPARE", "SMOOTH_MIN", "SMOOTH_MAX")
COLOR = ("RGB", "HSV", "HSL")
LABELS = {
    "ShaderNodeTree": {
        "ShaderNodeMath": ("operation", MATH),
        "ShaderNodeCombineColor": ("mode", COLOR),
        "ShaderNodeSeparateColor": ("mode", COLOR),
    },
    "GeometryNodeTree": {
        "FunctionNodeIntegerMath": ("operation", ("ADD", "POWER", "MULTIPLY_ADD")),
        "FunctionNodeCombineColor": ("mode", COLOR),
        "FunctionNodeSeparateColor": ("mode", COLOR),
        "GeometryNodeMeshLine": ("mode", ("OFFSET", "END_POINTS")),
    },
    "CompositorNodeTree": {
        "CompositorNodeCombineColor": ("mode", COLOR + ("YCC", "YUV")),
        "CompositorNodeSeparateColor": ("mode", COLOR + ("YCC", "YUV")),
    },
    "TextureNodeTree": {
        "TextureNodeMath": ("operation", MATH),
        "TextureNodeCombineColor": ("mode", COLOR),
    },
}
for kind, nodes in LABELS.items():
    tree = D.node_groups.new("Labels " + kind, kind)
    tree.use_fake_user = True
    for idname, (setting, values) in nodes.items():
        for v in values:
            setattr(tree.nodes.new(idname), setting, v)
    tree["labels"] = "\n".join(
        f"{n.name} {s.identifier} {s.label}" for n in tree.nodes for s in (*n.inputs, *n.outputs)
    )
    print("EDGE labels", kind, len(tree["labels"].splitlines()))

D.textures.new("Texture", "CLOUDS").use_fake_user = True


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
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=out, compress=True)
