# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Rigs as Blender 5.3 evaluates them, as the oracle for ours.

Run inside Blender, in the background, saving into a neutral folder (see make_test_blends.py):

    blender -b --factory-startup --python-exit-code 1 --python rig_reference.py -- MODE OUT_DIR TAG [COUNT VERTS]

Each mode writes OUT_DIR/TAG_MODE.blend, opens it again, and writes OUT_DIR/TAG_MODE.json.gz: the frames, and for each
of them the evaluated matrices (three rows of every column, hexadecimal bytes of the floats) of objects and bones;
for `chains` also the frames at which Blender's own answer turns on the last bit of its input (`unsettled`).
The settings are drawn at random from all that each property allows, the same in every run.

- `constraints`: for each type of constraint an armature ("TYPE") with bones and objects ("TYPE.o.N") that have one,
  with targets of every kind (objects, bones, bendy bones, vertex groups, curves) in every space; and stacks of
  several ("STACK"). The bones are "own.N", each between a parent and a child.
- `chains`: inverse kinematics with every option, limits, stretching, poles and several goals, spline IK along
  curves of every type, objects with every kind of parent, drivers that read bones and drivers of bones.
- `bones`: every way a bone takes on the transform of its parent, bendy bones with every handle, with the matrices of
  their segments, meshes deformed by armatures with every option, shape keys of meshes and paths, and
  constraints as they are made ("NEW").

`bench` writes a bigger file for timings (not committed): COUNT (40) characters of 49 bones with IK, poles, bendy
bones, copied and limited rotations, all animated, and a mesh of VERTS (100000) points deformed by the first; and
prints how long Blender takes per frame. The JSON has a part of the values, to check ours first.
"""

import math
import random
import struct
import sys

import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

FRAMES = [1.0, 7.0, 19.25, 30.0]
EULERS = ["XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX"]


def floats_hex(values):
    return struct.pack("<%df" % len(values), *values).hex()


def matrix_hex(m):
    return floats_hex([m[row][col] for col in range(4) for row in range(3)])


def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob


def curves_of(id_owner, name, id_type="OBJECT"):
    """The F-Curves of a new Action for an ID."""
    action = bpy.data.actions.new(name)
    slot = action.slots.new(id_type=id_type, name="Slot")
    bag = action.layers.new("Layer").strips.new(type="KEYFRAME").channelbag(slot, ensure=True)
    ad = id_owner.animation_data_create()
    ad.action = action
    ad.action_slot = slot
    return bag


def keys(bag, path, index, values, frames=(1.0, 16.0, 31.0), group=None):
    fc = bag.fcurves.new(path, index=index, group_name=group or "")
    fc.keyframe_points.add(len(values))
    for k, x, y in zip(fc.keyframe_points, frames, values):
        k.co = (x, y)
        k.interpolation = "LINEAR"
    fc.update()


def animate(r, bag, prefix="", rotation="rotation_euler", loc=2.0, rot=1.2, scale=0.5, base=(0, 0, 0), group=None,
            uniform=False):
    """Location, rotation and scale that change over the frames."""
    if loc:
        for i in range(3):
            keys(bag, prefix + "location", i, [base[i] + r.uniform(-loc, loc) for _ in range(3)], group=group)
    if rot:
        n = 4 if rotation == "rotation_quaternion" else 3
        for i in range(n):
            keys(bag, prefix + rotation, i, [r.uniform(-rot, rot) + (1.5 if n == 4 and i == 0 else 0)
                                             for _ in range(3)], group=group)
    if scale:
        same = [r.uniform(1.0 - scale, 1.0 + scale) for _ in range(3)]
        for i in range(3):
            keys(bag, prefix + "scale", i, same if uniform else [r.uniform(1.0 - scale, 1.0 + scale) for _ in range(3)],
                 group=group)


def random_transform(r, ob, loc=3.0):
    ob.location = [r.uniform(-loc, loc) for _ in range(3)]
    ob.rotation_mode = r.choice(EULERS + ["QUATERNION", "AXIS_ANGLE"])
    ob.rotation_euler = [r.uniform(-2.5, 2.5) for _ in range(3)]
    ob.rotation_quaternion = Quaternion([r.uniform(-1, 1) for _ in range(4)]).normalized()
    ob.rotation_axis_angle = [r.uniform(-3, 3)] + [r.uniform(-1, 1) for _ in range(3)]
    ob.scale = [r.uniform(0.5, 1.8) for _ in range(3)]


def armature(name, build):
    """An armature object; `build` makes its edit bones."""
    arm = bpy.data.armatures.new(name)
    ob = link(bpy.data.objects.new(name, arm))
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    build(arm.edit_bones)
    bpy.ops.object.mode_set(mode="OBJECT")
    return ob


def bone(ebs, name, head, tail, parent=None, connect=False, roll=0.0):
    b = ebs.new(name)
    b.head, b.tail, b.roll = head, tail, roll
    if parent:
        b.parent = ebs[parent]
        b.use_connect = connect
    return b


# What constraints read from.


def make_targets(r):
    targets = {}
    for i in range(4):
        ob = link(bpy.data.objects.new("Empty%d" % i, None))
        ob.rotation_mode = EULERS[i]
        animate(r, curves_of(ob, "Empty%d" % i), loc=3.0, uniform=i == 0)
        targets[ob.name] = ob
    # One of them has a parent.
    targets["Empty3"].parent = targets["Empty0"]

    def build(ebs):
        bone(ebs, "plain", (0, 0, 0), (0, 0.5, 1), roll=0.4)
        bone(ebs, "up", (0, 0.5, 1), (0.3, 1, 2), "plain", True, roll=-0.6)
        bone(ebs, "bendy", (1, 0, 0), (1, 0.3, 2), roll=0.3).bbone_segments = 5
        bone(ebs, "bendy2", (1, 0.3, 2), (1.5, 0.3, 3), "bendy", True)

    arm = armature("Arm", build)
    arm.location = (0.4, -1.0, 0.3)
    arm.rotation_euler = (0.2, 0.5, -0.3)
    arm.scale = (1.2, 1.2, 1.2)
    bag = curves_of(arm, "Arm")
    for pb in arm.pose.bones:
        pb.rotation_mode = r.choice(EULERS)
        animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0.5, rot=0.8, scale=0.3)
    targets["Arm"] = arm

    mesh = bpy.data.meshes.new("Surface")
    n = 5
    verts = [((x - 2) * 1.2, (y - 2) * 1.1, 0.4 * math.sin(x * 1.3) * math.cos(y)) for y in range(n) for x in range(n)]
    faces = [(y * n + x, y * n + x + 1, (y + 1) * n + x + 1, (y + 1) * n + x) for y in range(n - 1)
             for x in range(n - 1)]
    mesh.from_pydata(verts, [], faces)
    for i, p in enumerate(mesh.polygons):
        p.use_smooth = i % 3 != 0
    for domain, kind, name in [("POINT", "FLOAT_VECTOR", "vec"), ("FACE", "QUATERNION", "quat"),
                               ("CORNER", "FLOAT4X4", "mat"), ("EDGE", "FLOAT", "num")]:
        a = mesh.attributes.new(name, kind, domain)
        for d in a.data:
            if kind == "FLOAT_VECTOR":
                d.vector = [r.uniform(-1, 1) for _ in range(3)]
            elif kind == "QUATERNION":
                d.value = Quaternion([r.uniform(-1, 1) for _ in range(4)]).normalized()
            elif kind == "FLOAT":
                d.value = r.uniform(-2, 2)
            else:
                m = Matrix.LocRotScale([r.uniform(-1, 1) for _ in range(3)], Euler([r.uniform(-1, 1) for _ in range(3)]),
                                       [r.uniform(0.5, 1.5) for _ in range(3)])
                d.value = m
    surface = link(bpy.data.objects.new("Surface", mesh))
    for k, verts in enumerate([range(8), range(10, 25, 2)]):
        g = surface.vertex_groups.new(name="group%d" % k)
        for v in verts:
            g.add([v], r.uniform(0.1, 1.0), "REPLACE")
    animate(r, curves_of(surface, "Surface"), loc=0.6, rot=0.4, scale=0.3)
    targets["Surface"] = surface

    # Without open edges: the original's answers for "Target Normal Project" differ from run to run on a surface with
    # some (`shrinkwrap_build_boundary_data` adds up in memory that nobody set to zero).
    solid = bpy.data.meshes.new("Solid")
    n, rings = 7, 4
    verts = [(0, 0, -1.2)] + [(math.cos(a) * s, math.sin(a) * s, -math.cos(b) * 1.2) for b in
                              [(k + 1) * math.pi / (rings + 1) for k in range(rings)] for s in [1.5 * math.sin(b)]
                              for a in [(i + 0.3 * math.sin(b)) * math.tau / n for i in range(n)]] + [(0, 0, 1.2)]
    top, last = len(verts) - 1, 1 + (rings - 1) * n
    faces = [(0, 1 + (i + 1) % n, 1 + i) for i in range(n)] + [(top, last + i, last + (i + 1) % n) for i in range(n)]
    faces += [(1 + k * n + i, 1 + k * n + (i + 1) % n, 1 + (k + 1) * n + (i + 1) % n, 1 + (k + 1) * n + i)
              for k in range(rings - 1) for i in range(n)]
    solid.from_pydata(verts, [], faces)
    for i, p in enumerate(solid.polygons):
        p.use_smooth = i % 4 != 0
    solid = link(bpy.data.objects.new("Solid", solid))
    animate(r, curves_of(solid, "Solid"), loc=0.6, rot=0.4, scale=0.3)
    targets["Solid"] = solid

    for k, kind in enumerate(["BEZIER", "NURBS", "POLY", "BEZIER", "NURBS", "BEZIER"]):
        targets["Path%d" % k] = make_path(r, "Path%d" % k, kind, cyclic=k in (3, 4), flat=k == 5, twist=k)
    return targets


def make_path(r, name, kind, cyclic=False, flat=False, twist=0, size=2.5):
    cu = bpy.data.curves.new(name, "CURVE")
    cu.dimensions = "2D" if flat else "3D"
    cu.twist_mode = ["MINIMUM", "Z_UP", "TANGENT"][twist % 3]
    cu.twist_smooth = [0.0, 1.5][twist // 3 % 2]
    cu.path_duration = 30
    cu.use_path = True
    cu.use_path_follow = r.random() < 0.6
    cu.use_path_clamp = r.random() < 0.5
    cu.use_radius = r.random() < 0.5
    s = cu.splines.new(kind)
    n = 5
    points = s.bezier_points if kind == "BEZIER" else s.points
    points.add(n - 1)
    for i, p in enumerate(points):
        angle = i / n * math.tau if cyclic else i * 0.5
        co = [size * math.cos(angle), size * math.sin(angle), 0.0 if flat else r.uniform(-1, 1)]
        co = [co[0] + r.uniform(-0.3, 0.3), co[1] + r.uniform(-0.3, 0.3), co[2]]
        if kind == "BEZIER":
            p.co = co
            p.handle_left_type = p.handle_right_type = r.choice(["AUTO", "VECTOR", "ALIGNED", "FREE"])
            p.handle_left = [c + r.uniform(-0.5, 0.0) for c in co]
            p.handle_right = [c + r.uniform(0.0, 0.5) for c in co]
        else:
            p.co = co + [r.uniform(0.6, 1.6)]
        p.tilt = r.uniform(-1, 1)
        p.radius = r.uniform(0.5, 1.5)
    s.use_cyclic_u = cyclic
    s.resolution_u = r.choice([4, 7, 12])
    if kind == "NURBS":
        s.order_u = r.choice([3, 4])
        s.use_endpoint_u = not cyclic
    elif kind == "BEZIER":
        s.tilt_interpolation = r.choice(["LINEAR", "CARDINAL", "BSPLINE", "EASE"])
        s.radius_interpolation = r.choice(["LINEAR", "CARDINAL", "BSPLINE", "EASE"])
    ob = link(bpy.data.objects.new(name, cu))
    ob.location = [r.uniform(-1, 1) for _ in range(3)]
    ob.rotation_euler = [r.uniform(-0.6, 0.6) for _ in range(3)]
    ob.scale = [r.uniform(0.8, 1.3) for _ in range(3)]
    keys(curves_of(cu, name, "CURVE"), "eval_time", 0, [r.uniform(-5, 10), 17.0, r.uniform(25, 45)])
    return ob


# Constraints.

TYPES = [
    "COPY_LOCATION", "COPY_ROTATION", "COPY_SCALE", "COPY_TRANSFORMS", "LIMIT_DISTANCE", "LIMIT_LOCATION",
    "LIMIT_ROTATION", "LIMIT_SCALE", "MAINTAIN_VOLUME", "TRANSFORM", "CLAMP_TO", "DAMPED_TRACK", "LOCKED_TRACK",
    "STRETCH_TO", "TRACK_TO", "ACTION", "ARMATURE", "CHILD_OF", "FLOOR", "FOLLOW_PATH", "PIVOT", "SHRINKWRAP",
    "GEOMETRY_ATTRIBUTE",
]
# Numbers that are set to something that makes sense for the size of these rigs.
RANGES = {
    "influence": (0.15, 1.0), "distance": (0.0, 2.0), "volume": (0.3, 3.0), "rest_length": (0.5, 3.0),
    "bulge": (0.2, 3.0), "bulge_min": (0.3, 1.0), "bulge_max": (1.0, 2.0), "bulge_smooth": (0.0, 1.0),
    "power": (0.3, 2.0), "offset": (-1.5, 1.5), "offset_factor": (0.0, 1.0), "head_tail": (0.0, 1.0),
    "project_limit": (0.0, 5.0), "eval_time": (0.0, 1.0), "sample_index": (0, 30), "pole_angle": (-3.1, 3.1),
    "weight": (0.1, 1.0), "orient_weight": (0.1, 1.0),
}
SKIP = {
    "name", "type", "is_valid", "active", "mute", "enabled", "show_expanded", "is_override_data", "error_location",
    "error_rotation", "target", "subtarget", "pole_target", "pole_subtarget", "space_object", "space_subtarget",
    "action", "action_slot", "action_slot_handle", "last_slot_identifier", "action_suitable_slots", "targets",
    "inverse_matrix", "set_inverse_pending", "attribute_name", "use_bbone_shape", "rna_type", "iterations",
    "chain_count", "joint_bindings",
}


def setup(r, con, targets, owner, uses=None):
    """Every property of a constraint by chance."""
    kind = con.type
    props = con.bl_rna.properties
    for p in props:
        if p.identifier in SKIP or p.is_readonly:
            continue
        name = p.identifier
        if p.type == "ENUM" and not p.is_enum_flag:
            items = [i.identifier for i in p.enum_items]
            if name in ("owner_space", "target_space"):
                items = ["WORLD", "LOCAL", "CUSTOM"]
                if isinstance(owner, bpy.types.PoseBone):
                    items += ["POSE", "LOCAL_WITH_PARENT"] * 2
                    if name == "target_space":
                        items.append("LOCAL_OWNER_ORIENT")
            if not items:
                continue
            try:
                setattr(con, name, r.choice(items))
            except TypeError:
                pass
        elif p.type == "BOOLEAN" and not p.is_array:
            setattr(con, name, r.random() < 0.5)
        elif p.type in ("FLOAT", "INT"):
            lo, hi = RANGES.get(name, (max(p.soft_min, -2.0), min(p.soft_max, 2.0)))
            if p.is_array:
                setattr(con, name, [r.uniform(lo, hi) for _ in range(p.array_length)])
            elif p.type == "INT":
                setattr(con, name, int(r.uniform(lo, hi)))
            else:
                setattr(con, name, r.uniform(lo, hi))
    con.influence = 1.0 if r.random() < 0.6 else r.uniform(0.1, 0.95)
    if "head_tail" in props and r.random() < 0.3:
        con.head_tail = 0.0
    if "use_bbone_shape" in props:
        con.use_bbone_shape = r.random() < 0.5
    if "CUSTOM" in (con.owner_space, getattr(con, "target_space", "")):
        # Curves want another kind of data of all their targets.
        on_curve = kind in ("CLAMP_TO", "FOLLOW_PATH")
        con.space_object = targets["Empty1" if on_curve else r.choice(["Empty1", "Arm", "Surface"])]
        if con.space_object.type == "ARMATURE" and r.random() < 0.7:
            con.space_subtarget = "up"
    # Limits the right way around, most of the time.
    for a in ("x", "y", "z"):
        for lo, hi in (("min_%s" % a, "max_%s" % a), ("from_min_%s" % a, "from_max_%s" % a),
                       ("from_min_%s_rot" % a, "from_max_%s_rot" % a),
                       ("from_min_%s_scale" % a, "from_max_%s_scale" % a)):
            if lo in props and getattr(con, lo) > getattr(con, hi) and r.random() < 0.9:
                x, y = getattr(con, lo), getattr(con, hi)
                setattr(con, lo, y)
                setattr(con, hi, x)
    if kind == "ARMATURE":
        for _ in range(r.choice([1, 2, 3])):
            t = con.targets.new()
            t.target = targets["Arm"]
            t.subtarget = r.choice(["plain", "up", "bendy", "bendy2"])
            t.weight = r.uniform(0.1, 1.0)
        return
    if "target" not in props:
        return
    if kind in ("CLAMP_TO", "FOLLOW_PATH"):
        con.target = targets["Path%d" % r.randrange(6)]
    elif kind in ("SHRINKWRAP", "GEOMETRY_ATTRIBUTE"):
        con.target = targets["Surface"]
    else:
        pick = uses or r.choice(["Empty", "Empty", "Arm", "Arm", "Surface", "own"])
        if pick == "own" and not isinstance(owner, bpy.types.PoseBone):
            pick = "Empty"
        if pick == "Empty":
            con.target = targets["Empty%d" % r.randrange(4)]
        elif pick == "own":
            con.target, con.subtarget = owner.id_data, r.choice(["tgt", "tgt.up"])
        elif pick == "Arm":
            con.target = targets["Arm"]
            con.subtarget = r.choice(["plain", "up", "bendy", "bendy2", ""])
        else:
            con.target = targets["Surface"]
            con.subtarget = r.choice(["group0", "group1", ""])
    if kind == "CHILD_OF":
        con.inverse_matrix = Matrix.LocRotScale([r.uniform(-1, 1) for _ in range(3)],
                                                Euler([r.uniform(-1, 1) for _ in range(3)]),
                                                [r.uniform(0.7, 1.4) for _ in range(3)])
        con.set_inverse_pending = r.random() < 0.3
    elif kind == "ACTION":
        con.action = targets["action"]
        con.action_slot = con.action.slots[0]
        con.frame_start, con.frame_end = r.choice([(1, 31), (31, 1), (5, 20)])
        con.min, con.max = r.choice([(-1.0, 1.0), (0.5, 1.5), (1.0, -2.0)])
        if "ROTATION" in con.transform_channel:
            con.min, con.max = con.min * 60, con.max * 60
    elif kind == "GEOMETRY_ATTRIBUTE":
        con.attribute_name = r.choice(["vec", "quat", "mat", "num", "position", "group0"])
        if r.random() < 0.7:
            con.data_type = {"quat": "QUATERNION", "mat": "FLOAT4X4"}.get(con.attribute_name, "VECTOR")
    elif kind == "SHRINKWRAP":
        con.distance = r.choice([0.0, 0.3, 0.8])
        con.project_limit = r.choice([0.0, 0.0, 4.0])
        if con.shrinkwrap_type == "TARGET_PROJECT" or r.random() < 0.3:
            con.target = targets["Solid"]


def constraint_action(r):
    """An Action for the Action constraint: an object's transform, and that of bones by their names."""
    ob = bpy.data.objects.new("ActionOwner", None)
    bag = curves_of(ob, "ForConstraint")
    ob.animation_data.action.use_fake_user = True
    animate(r, bag, loc=1.0, rot=1.0)
    for i in range(0, 40, 2):
        prefix = 'pose.bones["own.%d"].' % i
        animate(r, bag, prefix, loc=1.0, rot=1.0, group="own.%d" % i if i % 4 else None)
        animate(r, bag, prefix, rotation="rotation_quaternion", loc=0, scale=0, group="own.%d" % i if i % 4 else None)
    action = ob.animation_data.action
    bpy.data.objects.remove(ob)
    return action


def constraints(tag):
    r = random.Random(3)
    targets = make_targets(r)
    targets["action"] = constraint_action(r)
    for kind in TYPES + ["STACK"]:
        bones, objects = (14, 8) if kind != "STACK" else (36, 16)

        def build(ebs):
            bone(ebs, "tgt", (3, 0, 0), (3, 0.4, 0.8), roll=0.5)
            bone(ebs, "tgt.up", (3, 0.4, 0.8), (3.2, 0.4, 1.6), "tgt", roll=0.2)
            for i in range(bones):
                x = i * 0.5
                d = Vector([r.uniform(-1, 1) for _ in range(3)]).normalized()
                bone(ebs, "base.%d" % i, (x, 1, 0), (x, 1 + 0.5, 0.2), roll=r.uniform(-2, 2))
                bone(ebs, "own.%d" % i, (x, 1.5, 0.2), Vector((x, 1.5, 0.2)) + d, "base.%d" % i, i % 4 == 0,
                     r.uniform(-2, 2))
                end = Vector((x, 1.5, 0.2)) + d
                bone(ebs, "end.%d" % i, end, end + Vector((0, 0.1, 0.6)), "own.%d" % i, i % 3 == 0)

        ob = armature(kind, build)
        ob.location = [r.uniform(-0.5, 0.5) for _ in range(3)]
        ob.rotation_euler = [r.uniform(-0.5, 0.5) for _ in range(3)]
        ob.scale = [1.1, 1.1, 1.1] if kind != "STACK" else [1.1, 0.9, 1.2]
        bag = curves_of(ob, kind)
        for pb in ob.pose.bones:
            pb.rotation_mode = r.choice(EULERS + ["QUATERNION"])
            rotation = "rotation_quaternion" if pb.rotation_mode == "QUATERNION" else "rotation_euler"
            if not pb.name.startswith("end"):
                animate(r, bag, 'pose.bones["%s"].' % pb.name, rotation, loc=0.5, rot=0.7, scale=0.3)
            if pb.name.startswith("own"):
                for _ in range(1 if kind != "STACK" else r.choice([2, 3, 4])):
                    setup(r, pb.constraints.new(kind if kind != "STACK" else r.choice(TYPES)), targets, pb)
        for i in range(objects):
            o = link(bpy.data.objects.new("%s.o.%d" % (kind, i), None))
            random_transform(r, o)
            if i % 3 == 0:
                o.parent = targets["Empty2"]
                o.matrix_parent_inverse = Matrix.LocRotScale((0.2, 0.3, -0.5), Euler((0.3, 0.2, 0.1)), (1.1, 1.1, 1.1))
            for _ in range(1 if kind != "STACK" else r.choice([2, 3, 4])):
                setup(r, o.constraints.new(kind if kind != "STACK" else r.choice(TYPES)), targets, o)


# Chains, parents and drivers.


def chain_bones(r, ebs, prefix, n, start, branch=None):
    p, d = Vector(start), Vector((0, 0.15, 1))
    for i in range(n):
        length = r.uniform(0.5, 0.9)
        d = (d + Vector([r.uniform(-0.5, 0.5) for _ in range(3)])).normalized()
        parent = "%s.%d" % (prefix, i - 1) if i else branch
        bone(ebs, "%s.%d" % (prefix, i), p, p + d * length, parent, i > 0 and r.random() < 0.8, r.uniform(-1, 1))
        p = p + d * length
    return p


def ik(r, targets):
    """Chains with every option of the IK constraint and of the bones in them."""
    count = 36
    ends = {}

    def build(ebs):
        bone(ebs, "root", (0, 0, -1), (0, 0, 0))
        for i in range(count):
            n = r.choice([1, 2, 3, 3, 4, 6])
            end = chain_bones(r, ebs, "c%d" % i, n, (i * 1.5, 0, 0), "root" if i % 2 else None)
            ends[i] = (n, end)
            # Targets that are bones of the same armature.
            bone(ebs, "goal%d" % i, end + Vector((0.4, 0.2, 0.2)), end + Vector((0.4, 0.6, 0.2)), roll=0.5)
            bone(ebs, "pole%d" % i, (i * 1.5 + 1.0, -1.5, 1.0), (i * 1.5 + 1.0, -1.5, 1.4))

    ob = armature("IK", build)
    ob.location, ob.rotation_euler = (0.3, 0.2, 0.1), (0.1, 0.2, 0.3)
    bag = curves_of(ob, "IK")
    for pb in ob.pose.bones:
        if pb.name.startswith(("goal", "pole")):
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0.7, rot=0.6, scale=0.2)
        elif r.random() < 0.5:
            pb.rotation_mode = "XYZ"
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0, rot=0.3, scale=0.0 if r.random() < 0.7 else 0.2)
        if pb.name.startswith("c"):
            for a in "xyz":
                if r.random() < 0.15:
                    setattr(pb, "lock_ik_%s" % a, True)
                if r.random() < 0.25:
                    setattr(pb, "use_ik_limit_%s" % a, True)
                    setattr(pb, "ik_min_%s" % a, r.uniform(-1.5, 0.0))
                    setattr(pb, "ik_max_%s" % a, r.uniform(0.0, 1.5))
                if r.random() < 0.2:
                    setattr(pb, "ik_stiffness_%s" % a, r.uniform(0.0, 0.9))
            if r.random() < 0.3:
                pb.ik_stretch = r.uniform(0.05, 0.8)
    for i, (n, _) in ends.items():
        tip = ob.pose.bones["c%d.%d" % (i, n - 1)]
        con = tip.constraints.new("IK")
        con.iterations = r.choice([500, 500, 40, 12])
        # Those with a parent stop before it: all of them would be one tree.
        con.chain_count = r.choice([n, 2, 3, n] if i % 2 else [0, 2, 3, n])
        if i % 2:
            con.chain_count = min(con.chain_count, n)
        con.use_tail = r.random() < 0.8
        con.use_stretch = r.random() < 0.6
        con.use_location = r.random() < 0.95
        con.use_rotation = r.random() < 0.3
        con.weight, con.orient_weight = r.choice([(1.0, 1.0), (0.6, 0.3)])
        con.influence = 1.0 if r.random() < 0.6 else r.uniform(0.2, 0.9)
        if i % 3 == 0:
            con.target = targets["Empty%d" % r.randrange(3)]
        elif i % 3 == 1:
            con.target, con.subtarget = ob, "goal%d" % i
        else:
            con.target, con.subtarget = targets["Arm"], r.choice(["plain", "bendy"])
        if i % 4 == 2:
            con.pole_target, con.pole_subtarget = ob, "pole%d" % i
            con.pole_angle = r.uniform(-3, 3)
        if i % 7 == 3:
            # Another constraint on a bone of the chain, and one that has its tip as target.
            setup(r, ob.pose.bones["c%d.0" % i].constraints.new("COPY_ROTATION"), targets, tip, "Empty")


def ik_trees(r):
    """Branches on one root that each have a goal, solved together."""
    count = 14
    ends = {}

    def build(ebs):
        for i in range(count):
            x = i * 2.0
            trunk = r.choice([1, 2, 3])
            p = chain_bones(r, ebs, "t%d" % i, trunk, (x, 0, 0))
            for b in range(r.choice([2, 2, 3, 4])):
                n = r.choice([1, 2, 3])
                name = "t%d.b%d" % (i, b)
                # Most of them start at the end of the trunk, some lower.
                at = trunk - 1 if b % 3 != 2 else 0
                end = chain_bones(r, ebs, name, n, ebs["t%d.%d" % (i, at)].tail if at != trunk - 1 else p, "t%d.%d" % (i, at))
                ends[name] = (n, i)
                bone(ebs, "goal." + name, end, end + Vector((0, 0.3, 0.1)), roll=0.5)

    ob = armature("TREES", build)
    bag = curves_of(ob, "TREES")
    for pb in ob.pose.bones:
        pb.rotation_mode = "XYZ"
        if pb.name.startswith("goal"):
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0.25, rot=0.3, scale=0)
        elif r.random() < 0.4:
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0, rot=0.15, scale=0)
        for a in "xyz":
            if r.random() < 0.1:
                setattr(pb, "ik_stiffness_%s" % a, r.uniform(0.0, 0.8))
        if r.random() < 0.2:
            pb.ik_stretch = r.uniform(0.05, 0.5)
    for name, (n, i) in ends.items():
        con = ob.pose.bones["%s.%d" % (name, n - 1)].constraints.new("IK")
        con.target, con.subtarget = ob, "goal." + name
        con.chain_count = 0
        con.iterations = [500, 60, 15][i % 3]
        con.use_stretch = i % 4 != 1
        con.use_rotation = i % 5 == 2
        con.weight = r.choice([1.0, 1.0, 0.5])
        con.influence = 0.7 if i % 7 == 6 else 1.0


def spline_ik(r, targets):
    count = 18
    size = {}

    def build(ebs):
        for i in range(count):
            size[i] = r.choice([2, 4, 5, 7])
            chain_bones(r, ebs, "s%d" % i, size[i], (i * 1.0, 0, 0))

    ob = armature("SPLINE", build)
    ob.location, ob.rotation_euler = (0.2, -0.3, 0.1), (0.2, 0.1, -0.2)
    bag = curves_of(ob, "SPLINE")
    for pb in ob.pose.bones:
        if r.random() < 0.6:
            pb.rotation_mode = "XYZ"
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0, rot=0.4, scale=0.25)
    for i, n in size.items():
        con = ob.pose.bones["s%d.%d" % (i, n - 1)].constraints.new("SPLINE_IK")
        con.target = targets["Path%d" % (i % 6)]
        con.chain_count = r.choice([n, n, max(1, n - 1)])
        for name in ("use_chain_offset", "use_even_divisions", "use_curve_radius", "use_bulge_min", "use_bulge_max",
                     "use_original_scale"):
            setattr(con, name, r.random() < 0.4)
        con.y_scale_mode = ["NONE", "FIT_CURVE", "BONE_ORIGINAL"][i % 3]
        con.xz_scale_mode = r.choice(["NONE", "BONE_ORIGINAL", "INVERSE_PRESERVE", "VOLUME_PRESERVE"])
        con.bulge, con.bulge_min, con.bulge_max = r.uniform(0.3, 2), r.uniform(0.3, 1), r.uniform(1, 2)
        con.bulge_smooth = r.random()
        con.influence = 1.0 if r.random() < 0.6 else r.uniform(0.2, 0.9)


def parents(r, targets):
    for i in range(24):
        o = link(bpy.data.objects.new("PARENT.o.%d" % i, None))
        random_transform(r, o)
        kind = ["BONE", "BONE", "VERTEX", "VERTEX_3", "OBJECT", "ARMATURE"][i % 6]
        o.parent = targets["Arm" if kind in ("BONE", "ARMATURE") else "Surface" if "VERTEX" in kind else "Path%d" % (i // 6)]
        o.parent_type = kind
        if kind == "BONE":
            o.parent_bone = ["plain", "up", "bendy"][i % 3]
            o.parent_bone_head_tail_factor = r.choice([0.0, 1.0, 0.4])
        elif "VERTEX" in kind:
            o.parent_vertices = [r.randrange(25) for _ in range(3)]
        o.track_axis = r.choice(["POS_X", "POS_Y", "POS_Z", "NEG_X", "NEG_Y", "NEG_Z"])
        o.up_axis = r.choice(["X", "Y", "Z"])
        o.matrix_parent_inverse = Matrix.LocRotScale((0.1, 0.2, 0.3), Euler((0.1, 0.2, 0.3)), (1.1, 1.1, 1.1))
    targets["Arm"].data.bones["plain"].use_relative_parent = True


def drivers(r, targets):
    """Drivers that read bones, and drivers of bones and of the influence of constraints."""

    def build(ebs):
        for i in range(20):
            chain_bones(r, ebs, "b%d" % i, 2, (i * 1.0, 0, 0))

    ob = armature("DRIVER", build)
    bag = curves_of(ob, "DRIVER")
    for pb in ob.pose.bones:
        pb.rotation_mode = r.choice(EULERS)
        if pb.name.endswith(".0"):
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0.5, rot=0.8, scale=0.3)
    channels = ["LOC_X", "LOC_Y", "LOC_Z", "ROT_X", "ROT_Y", "ROT_Z", "ROT_W", "SCALE_X", "SCALE_Y", "SCALE_Z",
                "SCALE_AVG"]
    modes = ["AUTO", "XYZ", "ZYX", "QUATERNION", "SWING_TWIST_X", "SWING_TWIST_Y", "SWING_TWIST_Z"]
    for i in range(20):
        pb = ob.pose.bones["b%d.1" % i]
        con = pb.constraints.new("COPY_ROTATION" if i % 2 else "COPY_LOCATION")
        con.target = targets["Empty1"]
        path = ["location", 'constraints["%s"].influence' % con.name, "scale", "rotation_euler"][i % 4]
        fc = pb.driver_add(path, i % 3) if i % 4 != 1 else con.driver_add("influence")
        d = fc.driver
        d.type = r.choice(["AVERAGE", "SUM", "MAX"])
        for _ in range(r.choice([1, 2])):
            v = d.variables.new()
            v.type = r.choice(["TRANSFORMS", "TRANSFORMS", "TRANSFORMS", "ROTATION_DIFF", "LOC_DIFF"])
            for t in v.targets:
                # Their own chain's root, a bone with constraints before this one, or one of another armature.
                if r.random() < 0.3:
                    t.id, t.bone_target = targets["Arm"], r.choice(["plain", "up", "bendy"])
                elif i and r.random() < 0.5:
                    t.id, t.bone_target = ob, "b%d.1" % r.randrange(i)
                else:
                    t.id, t.bone_target = ob, "b%d.0" % i
                t.transform_type = r.choice(channels)
                t.transform_space = r.choice(["WORLD_SPACE", "TRANSFORM_SPACE", "LOCAL_SPACE"])
                t.rotation_mode = r.choice(modes)


def chains(tag):
    r = random.Random(5)
    targets = make_targets(r)
    ik(r, targets)
    ik_trees(r)
    spline_ik(r, targets)
    parents(r, targets)
    drivers(r, targets)


# Bones and what they deform.


def inherit(r):
    """Each way to take on the parent's transform, with scale and shear in the parents."""
    scales = ["FULL", "FIX_SHEAR", "ALIGNED", "AVERAGE", "NONE", "NONE_LEGACY"]

    def build(ebs):
        for i in range(48):
            b = bone(ebs, "p%d" % i, (i * 0.5, 0, 0), (i * 0.5, 0.2, 1), roll=r.uniform(-2, 2))
            p = chain_bones(r, ebs, "k%d" % i, 2, b.tail, b.name)
            for j in range(2):
                k = ebs["k%d.%d" % (i, j)]
                k.inherit_scale = scales[(i + j) % 6]
                k.use_inherit_rotation = i % 12 < 6 or j == 1
                k.use_local_location = i % 24 < 12
                k.use_connect = i % 5 == 0

    ob = armature("INHERIT", build)
    ob.scale = (1.0, 1.3, 0.8)
    bag = curves_of(ob, "INHERIT")
    for pb in ob.pose.bones:
        pb.rotation_mode = r.choice(EULERS + ["QUATERNION", "AXIS_ANGLE"])
        if pb.rotation_mode == "AXIS_ANGLE":
            pb.rotation_axis_angle = [r.uniform(-2, 2) for _ in range(4)]
            animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0.5, rot=0, scale=0.6)
        else:
            rotation = "rotation_quaternion" if pb.rotation_mode == "QUATERNION" else "rotation_euler"
            animate(r, bag, 'pose.bones["%s"].' % pb.name, rotation, loc=0.5, rot=0.9, scale=0.6)
    # One below zero.
    ob.pose.bones["p7"].scale = (-1, 1, 1)


def bendy(r):
    handles = ["AUTO", "ABSOLUTE", "RELATIVE", "TANGENT"]

    def build(ebs):
        for i in range(32):
            bone(ebs, "h%d" % i, (i * 0.6, -1, 0.5), (i * 0.6, -1, 1.2))
            chain_bones(r, ebs, "b%d" % i, 3, (i * 0.6, 0, 0))
            for j in range(3):
                b = ebs["b%d.%d" % (i, j)]
                b.bbone_segments = r.choice([1, 2, 4, 8]) if j != 1 else r.choice([3, 6, 11])
                b.bbone_handle_type_start, b.bbone_handle_type_end = handles[i % 4], handles[i // 4 % 4]
                if i % 4:
                    b.bbone_custom_handle_start = ebs[r.choice(["h%d" % i, "b%d.%d" % (i, (j + 1) % 3)])]
                if i // 4 % 4:
                    b.bbone_custom_handle_end = ebs[r.choice(["h%d" % i, "b%d.%d" % (i, (j + 2) % 3)])]
                b.bbone_mapping_mode = r.choice(["STRAIGHT", "CURVED"])
                for name in ("use_endroll_as_inroll", "use_scale_easing", "bbone_handle_use_ease_start",
                             "bbone_handle_use_ease_end"):
                    if r.random() < 0.4:
                        setattr(b, name, True)
                if r.random() < 0.4:
                    b.bbone_handle_use_scale_start = [r.random() < 0.5 for _ in range(3)]
                    b.bbone_handle_use_scale_end = [r.random() < 0.5 for _ in range(3)]
                if r.random() < 0.6:
                    for name, size in (("bbone_rollin", 1.5), ("bbone_rollout", 1.5), ("bbone_curveinx", 0.3),
                                       ("bbone_curveinz", 0.3), ("bbone_curveoutx", 0.3), ("bbone_curveoutz", 0.3)):
                        setattr(b, name, r.uniform(-size, size))
                    b.bbone_easein, b.bbone_easeout = r.uniform(0.2, 1.8), r.uniform(0.2, 1.8)
                    b.bbone_scalein = [r.uniform(0.5, 1.5) for _ in range(3)]
                    b.bbone_scaleout = [r.uniform(0.5, 1.5) for _ in range(3)]

    ob = armature("BENDY", build)
    bag = curves_of(ob, "BENDY")
    for pb in ob.pose.bones:
        prefix = 'pose.bones["%s"].' % pb.name
        pb.rotation_mode = "XYZ"
        animate(r, bag, prefix, loc=0.3, rot=0.6, scale=0.0 if r.random() < 0.5 else 0.3)
        if pb.name.startswith("b") and r.random() < 0.5:
            for name in ("bbone_rollin", "bbone_rollout", "bbone_curveinx", "bbone_curveoutz", "bbone_easein"):
                keys(bag, prefix + name, 0, [r.uniform(-0.6, 0.6) for _ in range(3)])
            for k in range(3):
                keys(bag, prefix + "bbone_scalein", k, [r.uniform(0.6, 1.4) for _ in range(3)])
                keys(bag, prefix + "bbone_scaleout", k, [r.uniform(0.6, 1.4) for _ in range(3)])


def deform(r):
    def build(ebs):
        bone(ebs, "a", (0, 0, 0), (0, 0, 1), roll=0.3).bbone_segments = 6
        bone(ebs, "b", (0, 0, 1), (0.2, 0.3, 2), "a", True)
        bone(ebs, "c", (0.2, 0.3, 2), (0.2, 0.3, 3), "b", True).bbone_segments = 4
        bone(ebs, "far", (1, 1, 1), (1, 1.5, 1.5)).use_deform = False
        for b in ebs:
            b.head_radius, b.tail_radius = r.uniform(0.1, 0.5), r.uniform(0.1, 0.5)
            b.envelope_distance, b.envelope_weight = r.uniform(0.2, 1.0), r.uniform(0.3, 1.0)
        ebs["b"].use_envelope_multiply = True
        ebs["c"].bbone_mapping_mode = "CURVED"

    arm = armature("DEFORM", build)
    arm.location, arm.rotation_euler, arm.scale = (0.2, 0.1, -0.1), (0.1, 0.2, 0.3), (1.1, 0.9, 1.0)
    bag = curves_of(arm, "DEFORM")
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        animate(r, bag, 'pose.bones["%s"].' % pb.name, loc=0.2, rot=0.8, scale=0.3)
    for i in range(16):
        mesh = bpy.data.meshes.new("DEFORM.o.%d" % i)
        mesh.from_pydata([[r.uniform(-0.7, 0.9), r.uniform(-0.7, 0.9), r.uniform(-0.4, 3.4)] for _ in range(40)], [], [])
        ob = link(bpy.data.objects.new(mesh.name, mesh))
        ob.location, ob.scale = (0.1, 0.0, 0.1), (1.0, 1.1, 0.9)
        for name in ("a", "b", "c", "far", "mask", "none"):
            g = ob.vertex_groups.new(name=name)
            for v in range(40):
                if r.random() < 0.6:
                    g.add([v], r.random(), "REPLACE")
        m = ob.modifiers.new("Armature", "ARMATURE")
        m.object = arm
        m.use_vertex_groups = i % 4 != 3
        m.use_bone_envelopes = i % 4 in (1, 3)
        m.use_deform_preserve_volume = i % 8 >= 4
        if i >= 8:
            m.vertex_group = "mask"
            m.invert_vertex_group = i % 2 == 1


def shapes(r):
    """Meshes and paths with shape keys, mixed and one after another."""
    for i in range(14):
        n = 30
        if i < 10:
            data = bpy.data.meshes.new("SHAPE.o.%d" % i)
            data.from_pydata([[r.uniform(-1, 1) for _ in range(3)] for _ in range(n)], [], [])
            ob = link(bpy.data.objects.new(data.name, data))
            for name in ("half", "few"):
                g = ob.vertex_groups.new(name=name)
                for v in range(n if name == "half" else 5):
                    g.add([v], r.random(), "REPLACE")
        else:
            ob = make_path(r, "SHAPE.path.%d" % i, ["BEZIER", "NURBS", "POLY", "BEZIER"][i - 10], cyclic=i == 13)
            follower = link(bpy.data.objects.new("SHAPE.o.%d" % i, None))
            con = follower.constraints.new("FOLLOW_PATH")
            con.target = ob
            con.use_curve_follow = con.use_curve_radius = True
        for k in range(5):
            kb = ob.shape_key_add(name="Shape %d" % k, from_mix=False)
            for p in kb.data:
                for name in ("co", "handle_left", "handle_right"):
                    if hasattr(p, name) and k:
                        setattr(p, name, [c + r.uniform(-0.4, 0.4) for c in getattr(p, name)])
                if hasattr(p, "tilt") and k:
                    p.tilt, p.radius = r.uniform(-1, 1), r.uniform(0.5, 1.5)
            kb.interpolation = r.choice(["KEY_LINEAR", "KEY_CARDINAL", "KEY_CATMULL_ROM", "KEY_BSPLINE"])
            kb.slider_min, kb.slider_max = -1.0, 2.0
            if i < 10 and k and r.random() < 0.4:
                kb.vertex_group = r.choice(["half", "few"])
            if k > 1 and r.random() < 0.4:
                kb.relative_key = ob.data.shape_keys.key_blocks[k - 1]
            kb.mute = k > 0 and r.random() < 0.15
        keys_id = ob.data.shape_keys
        bag = curves_of(keys_id, "SHAPE.%d" % i, "KEY")
        if i % 3 == 2:
            # Absolute: the shapes are places in time.
            keys_id.use_relative = False
            bpy.context.view_layer.objects.active = ob
            bpy.ops.object.shape_key_retime()
            keys(bag, "eval_time", 0, [r.uniform(-5, 15), 22.0, r.uniform(35, 50)])
        else:
            for k in range(1, 5):
                keys(bag, 'key_blocks["Shape %d"].value' % k, 0, [r.uniform(-0.5, 1.5) for _ in range(3)])
        if i in (4, 7):
            ob.active_shape_key_index = 3
            ob.show_only_shape_key = True


def new_constraints():
    """One of each type as it is made, on an object and a bone."""
    ob = armature("NEW", lambda ebs: bone(ebs, "bone", (0, 0, 0), (0, 0, 1)))
    for owner in (ob, ob.pose.bones["bone"]):
        for kind in TYPES + ["IK", "SPLINE_IK"]:
            if kind != "IK" and kind != "SPLINE_IK" or owner != ob:
                owner.constraints.new(kind)


def bones(tag):
    r = random.Random(7)
    new_constraints()
    inherit(r)
    bendy(r)
    deform(r)
    shapes(r)


def bench(tag, count=40, verts=100000):
    """Characters as they are made for films, less the cloth and the faces."""
    r = random.Random(11)

    def build(ebs):
        bone(ebs, "hips", (0, 0, 1), (0, 0, 1.2))
        for i in range(4):
            b = bone(ebs, "spine.%d" % i, (0, 0, 1.2 + i * 0.2), (0, 0.02 * i, 1.4 + i * 0.2),
                     "spine.%d" % (i - 1) if i else "hips", i > 0)
            b.bbone_segments = 8
        for side, s in (("L", 1), ("R", -1)):
            for k, (start, d, parent) in enumerate([((0.2 * s, 0, 1.9), (0.3 * s, 0.03, 0), "spine.3"),
                                                    ((0.15 * s, 0, 1), (0, 0.03, -0.45), "hips")]):
                p = Vector(start)
                for i in range(3):
                    n = "limb%d.%d.%s" % (k, i, side)
                    q = p + Vector(d) * (1 if i < 2 else 0.4)
                    bone(ebs, n, p, q, "limb%d.%d.%s" % (k, i - 1, side) if i else parent, i > 0)
                    p = q
                bone(ebs, "goal%d.%s" % (k, side), p, p + Vector((0, 0.2, 0)))
                bone(ebs, "pole%d.%s" % (k, side), Vector(start) + Vector((0, 1, -0.4)), Vector(start) + Vector((0, 1, -0.2)))
                if k == 0:
                    for f in range(4):
                        for j in range(3):
                            a = p + Vector((0.04 * s * j, 0.02 * f, 0))
                            bone(ebs, "finger%d.%d.%s" % (f, j, side), a, a + Vector((0.04 * s, 0, 0)),
                                 "finger%d.%d.%s" % (f, j - 1, side) if j else "limb0.2.%s" % side, j > 0)

    for c in range(count):
        ob = armature("CHAR.%02d" % c, build)
        ob.location.x = c * 1.5
        bag = curves_of(ob, ob.name)
        for pb in ob.pose.bones:
            pb.rotation_mode = "XYZ"
            prefix = 'pose.bones["%s"].' % pb.name
            if pb.name.startswith(("goal", "pole", "hips")):
                animate(r, bag, prefix, loc=0.12, rot=0.2, scale=0)
            elif pb.name.startswith(("spine", "limb")) or ".0." in pb.name:
                animate(r, bag, prefix, loc=0, rot=0.15, scale=0)
            else:
                con = pb.constraints.new("COPY_ROTATION")
                con.target, con.subtarget = ob, pb.parent.name
                con.owner_space = con.target_space = "LOCAL"
                con = pb.constraints.new("LIMIT_ROTATION")
                con.owner_space, con.use_limit_x, con.max_x = "LOCAL", True, 0.2
        for side in "LR":
            for k in range(2):
                con = ob.pose.bones["limb%d.1.%s" % (k, side)].constraints.new("IK")
                con.target, con.subtarget, con.chain_count = ob, "goal%d.%s" % (k, side), 2
                con.pole_target, con.pole_subtarget, con.pole_angle = ob, "pole%d.%s" % (k, side), -1.5
    if verts:
        arm = bpy.data.objects["CHAR.00"]
        mesh = bpy.data.meshes.new("DEFORM.o.0")
        mesh.from_pydata([(r.uniform(-1, 1), r.uniform(-0.2, 0.2), r.uniform(0, 2)) for _ in range(verts)], [], [])
        ob = link(bpy.data.objects.new(mesh.name, mesh))
        names = [b.name for b in arm.data.bones if not b.name.startswith(("goal", "pole"))]
        groups = [ob.vertex_groups.new(name=n) for n in names]
        for v in range(verts):
            for g in r.sample(groups, 4):
                g.add([v], r.uniform(0.05, 1.0), "REPLACE")
        m = ob.modifiers.new("Armature", "ARMATURE")
        m.object = arm


def time_frames():
    import time

    scene = bpy.context.scene
    ob = bpy.data.objects.get("DEFORM.o.0")

    def frames(n):
        times = []
        for f in range(n):
            t = time.perf_counter()
            scene.frame_set(1 + (f * 7) % 31)
            times.append(time.perf_counter() - t)
        times.sort()
        return times[len(times) // 2] * 1000.0

    frames(10)
    whole = frames(120)
    print("bench: %d threads: %.3f ms a frame" % (scene.render.threads, whole))
    if ob:
        ob.modifiers[0].show_viewport = False
        frames(10)
        print("bench: without the deformed mesh: %.3f" % frames(120))
        for c in bpy.data.objects:
            for pb in c.pose.bones if c.pose else []:
                for con in pb.constraints:
                    con.enabled = False
        frames(10)
        print("bench: without constraints either: %.3f" % frames(120))


def values(tag):
    """The evaluated matrices of the open file at each frame."""
    scene = bpy.context.scene
    rows = []
    names = sorted(o.name for o in scene.objects)
    for frame in FRAMES:
        scene.frame_set(int(frame), subframe=frame % 1.0)
        dg = bpy.context.evaluated_depsgraph_get()
        row = {}
        for name in names:
            ob = scene.objects[name].evaluated_get(dg)
            row[name] = matrix_hex(ob.matrix_world)
            if ob.type == "ARMATURE":
                for pb in ob.pose.bones:
                    row["%s|%s" % (name, pb.name)] = matrix_hex(pb.matrix)
                    n = pb.bone.bbone_segments
                    if n > 1 and name in ("BENDY", "DEFORM"):
                        row["%s|%s|segments" % (name, pb.name)] = "".join(
                            matrix_hex(pb.bbone_segment_matrix(i, rest=rest)) for rest in (False, True)
                            for i in range(n + 1))
            elif ob.type == "MESH" and name.startswith(("DEFORM", "SHAPE")):
                row[name + "|vertices"] = floats_hex([c for v in ob.data.vertices for c in v.co])
        rows.append(row)
    return rows


def unsettled(rows):
    """Where the answer isn't settled: the frames at which a value moves by more than 1e-5 when the weights and the
    angles of the poles of the inverse kinematics change by their last bits. The solver stops after a number of
    steps, and in some chains the steps before that don't come together, so no other program can be held to them."""
    cons = [c for ob in bpy.data.objects if ob.pose for pb in ob.pose.bones for c in pb.constraints if c.type == "IK"]
    before = [(c.weight, c.pole_angle) for c in cons]
    frames = {}
    for change in (6e-8, 1.2e-7, 2.4e-7):
        for c, (weight, angle) in zip(cons, before):
            c.weight, c.pole_angle = weight * (1 - change), angle * (1 + change)
        for f, (row, other) in enumerate(zip(rows, values(None))):
            for k, v in row.items():
                a, b = (struct.unpack("<%df" % (len(h) // 8), bytes.fromhex(h)) for h in (v, other[k]))
                if any(abs(x - y) > 1e-5 for x, y in zip(a, b)):
                    frames.setdefault(k, set()).add(f)
    for c, (weight, angle) in zip(cons, before):
        c.weight, c.pole_angle = weight, angle
    return {k: sorted(v) for k, v in sorted(frames.items())}


def main():
    import gzip
    import json

    mode, out, tag, *more = sys.argv[sys.argv.index("--") + 1:]
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    {"constraints": constraints, "chains": chains, "bones": bones, "bench": bench}[mode](tag, *map(int, more))
    path = "%s/%s_%s" % (out, tag, mode)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.context.scene.frame_set(1)
    # These are only measured at the first use.
    for ob in bpy.data.objects:
        stacks = [ob.constraints] + [pb.constraints for pb in (ob.pose.bones if ob.pose else [])]
        for i, con in enumerate(c for s in stacks for c in s):
            if con.type == "STRETCH_TO" and i % 3 == 0:
                con.rest_length = 0.0
            elif con.type == "LIMIT_DISTANCE" and i % 3 == 0:
                con.distance = 0.0
    bpy.ops.wm.save_as_mainfile(filepath=path + ".blend", compress=True)
    bpy.ops.wm.open_mainfile(filepath=path + ".blend")
    rows = values(tag)
    keys_ = sorted(rows[0])
    # Each thing with its values of all frames after another.
    data = {"frames": FRAMES, "values": {k: "".join(row[k] for row in rows) for k in keys_}}
    if mode == "chains":
        data["unsettled"] = unsettled(rows)
        print("%d of %d values at a frame are unsettled" % (sum(map(len, data["unsettled"].values())),
                                                            len(keys_) * len(FRAMES)))
    text = json.dumps(data, separators=(",", ":"))
    with open(path + ".json.gz", "wb") as f:
        f.write(gzip.compress(text.encode(), mtime=0))
    print("%s: %d things at %d frames" % (mode, len(keys_), len(FRAMES)))
    if mode == "bench":
        time_frames()


main()
