# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Armatures edited by Blender 5.3, as the oracle for ours.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python armature_reference.py -- MODE OUT.json.gz

- `edit`: random armatures, each changed by one operator of edit mode: the edit bones before and after. The
  operation `mode` leaves edit mode and enters it again, with the bones as they are in between.
- `collections`: a long random walk over the functions of bone collections: the whole tree after each step.

Numbers are the hexadecimal bytes of 32-bit floats. Everything is drawn at random from one seed, so every run gives
the same file.
"""

import gzip
import json
import math
import random
import struct
import sys

import bpy
from mathutils import Euler, Vector

R = random.Random(5)
FLOATS = [
    "envelope_distance", "envelope_weight", "bbone_x", "bbone_z", "head_radius", "tail_radius", "bbone_rollin", "bbone_rollout",
    "bbone_curveinx", "bbone_curveinz", "bbone_curveoutx", "bbone_curveoutz", "bbone_easein", "bbone_easeout",
]
VECS = ["bbone_scalein", "bbone_scaleout"]
BITS = [
    "select", "select_head", "select_tail", "hide", "hide_select", "lock", "use_connect", "use_deform", "use_inherit_rotation",
    "use_local_location", "use_relative_parent", "use_cyclic_offset", "use_envelope_multiply",
]


def hexf(*v):
    return struct.pack("<%df" % len(v), *v).hex()


def dump_bone(b):
    return {
        "name": b.name,
        "parent": b.parent.name if b.parent else "",
        "prev": b.bbone_custom_handle_start.name if b.bbone_custom_handle_start else "",
        "next": b.bbone_custom_handle_end.name if b.bbone_custom_handle_end else "",
        "co": hexf(*b.head, *b.tail, b.roll),
        "f": hexf(*(getattr(b, n) for n in FLOATS), *(c for n in VECS for c in getattr(b, n))),
        "seg": b.bbone_segments,
        "bits": sum(1 << i for i, n in enumerate(BITS) if getattr(b, n)),
        "colls": [c.name for c in b.collections],
    }


def dump_colls(arm):
    index = {c.name: i for i, c in enumerate(arm.collections_all)}
    return {
        "all": [
            [c.name, index[c.parent.name] if c.parent else -1, int(c.is_visible), int(c.is_solo), int(c.is_expanded),
             int(c.is_visible_ancestors), int(c.is_visible_effectively), c.child_number]
            for c in arm.collections_all
        ],
        "roots": len(arm.collections),
        "active": [arm.collections.active_index, arm.collections.active_name],
        "solo": int(arm.collections.is_solo_active),
    }


def dump_edit(arm):
    a = arm.edit_bones.active
    return {"active": a.name if a else "", "bones": [dump_bone(b) for b in arm.edit_bones]}


def dump_rest(arm):
    """Bones have no `select` of their own: whether it was kept shows when edit mode is entered again."""
    out = []
    for b in arm.bones:
        rows = lambda m: [c for col in m.transposed() for c in col]
        out.append([b.name, b.parent.name if b.parent else "", hexf(
            *b.head, *b.tail, *b.head_local, *b.tail_local, b.length, *rows(b.matrix), *rows(b.matrix_local))])
    return {"bones": out, "members": [[c.name, [b.name for b in c.bones]] for c in arm.collections_all]}


NAMES = ["Arm.L", "Arm.R", "Leg_l", "Leg_r", "LeftEye", "RightEye", "r.Toe", "l.Toe", "Hand.L.001", "Hand.R.001"]


def make(count):
    """An armature in edit mode."""
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    for a in list(bpy.data.armatures):
        bpy.data.armatures.remove(a)
    arm = bpy.data.armatures.new("A")
    ob = bpy.data.objects.new("A", arm)
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.objects.active = ob
    if R.random() < 0.6:
        ob.rotation_euler = Euler([R.uniform(-3, 3) for _ in range(3)])
        ob.scale = [R.uniform(0.4, 2) for _ in range(3)]
        ob.location = [R.uniform(-2, 2) for _ in range(3)]
    bpy.context.view_layer.update()
    colls = []
    for i in range(R.choice([0, 0, 2, 4])):
        colls.append(arm.collections.new("C", parent=R.choice([None] + colls)))
    for c in colls:
        c.is_visible = R.random() < 0.85
        c.is_solo = R.random() < 0.08
    bpy.ops.object.mode_set(mode="EDIT")
    names = R.sample(NAMES, len(NAMES))
    bones = []
    for i in range(count):
        b = arm.edit_bones.new(names[i] if i < len(names) and R.random() < 0.8 else "Bone")
        parent = R.choice(bones[-3:]) if bones and R.random() < 0.8 else None
        b.head = [R.uniform(-2, 2) for _ in range(3)]
        b.tail = b.head + Vector([R.uniform(-2, 2) for _ in range(3)])
        kind = R.random()
        if parent:
            b.parent = parent
            if R.random() < 0.65:
                b.use_connect = True
                b.tail = b.head + Vector([R.uniform(-1, 1) for _ in range(3)])
            if kind < 0.12:  # In one line with its parent.
                b.tail = b.head + (parent.tail - parent.head) * 0.5
        if kind > 0.9:  # Along an axis.
            b.tail = b.head + Vector(R.choice([(0, 0, 1), (0, 1, 0), (0, -1, 0), (1, 0, 0), (0, 0, -0.5)]))
        b.roll = R.uniform(-math.pi, math.pi)
        for n in FLOATS:
            setattr(b, n, R.uniform(0.05, 1.5))
        for n in VECS:
            setattr(b, n, [R.uniform(0.5, 1.5) for _ in range(3)])
        b.bbone_segments = R.randint(1, 8)
        b.use_deform = R.random() < 0.7
        b.use_inherit_rotation = R.random() < 0.7
        b.lock = R.random() < 0.08
        for c in colls:
            if R.random() < 0.4:
                c.assign(b)
        bones.append(b)
    for b in bones:
        if R.random() < 0.2:
            b.bbone_custom_handle_start = R.choice(bones)
        if R.random() < 0.2:
            b.bbone_custom_handle_end = R.choice(bones)
    select = R.choice([0.3, 0.6, 1.0])
    for b in bones:
        on = R.random() < select
        b.select = b.select_head = b.select_tail = on
    for b in bones:
        if R.random() < 0.15:
            b.select_tail = not b.select_tail
        if R.random() < 0.1:
            b.hide_select = True
        if R.random() < 0.1:
            b.hide = True
    arm.edit_bones.active = R.choice(bones + [None]) if R.random() < 0.3 else R.choice(bones)
    arm.use_mirror_x = R.random() < 0.4
    return ob, arm


ROLLS = [
    "POS_X", "POS_Z", "GLOBAL_POS_X", "GLOBAL_POS_Y", "GLOBAL_POS_Z", "NEG_X", "NEG_Z", "GLOBAL_NEG_X", "GLOBAL_NEG_Y",
    "GLOBAL_NEG_Z", "ACTIVE", "CURSOR",
]
OPS = {
    "calculate_roll": lambda: {"type": R.choice(ROLLS), "axis_flip": R.random() < 0.5, "axis_only": R.random() < 0.5},
    "roll_clear": lambda: {"roll": struct.unpack("<f", struct.pack("<f", R.uniform(-3, 3)))[0]},
    "switch_direction": dict,
    "align": dict,
    "split": dict,
    "delete": dict,
    "dissolve": dict,
    "hide": lambda: {"unselected": R.random() < 0.5},
    "reveal": lambda: {"select": R.random() < 0.5},
}


def edit(out):
    cases = []
    for op in ["mode", *OPS]:
        for n in range(40):
            ob, arm = make(R.randint(1, 14))
            case = {"op": op, "mirror": int(arm.use_mirror_x), "colls": dump_colls(arm), "before": dump_edit(arm)}
            if op == "mode":
                if R.random() < 0.4:
                    b = R.choice(arm.edit_bones[:])
                    b.tail = b.head + Vector(R.choice([(0, 0, 0), (3e-7, 0, 0), (0, 1e-7, -2e-7)]))
                    case["before"] = dump_edit(arm)
                bpy.ops.object.mode_set(mode="OBJECT")
                case["rest"] = dump_rest(arm)
                bpy.ops.object.mode_set(mode="EDIT")
            else:
                args = OPS[op]()
                if op == "calculate_roll":
                    bpy.context.scene.cursor.location = [R.uniform(-3, 3) for _ in range(3)]
                    case["cursor"] = hexf(*bpy.context.scene.cursor.location)
                    case["world"] = hexf(*(c for col in ob.matrix_world.transposed() for c in col))
                try:
                    case["result"] = sorted(getattr(bpy.ops.armature, op)(**args))[0]
                except RuntimeError:
                    case["result"] = "ERROR"
                if "roll" in args:
                    args["roll"] = hexf(args["roll"])
                case["args"] = args
            case["after"] = dump_edit(arm)
            cases.append(case)
            bpy.ops.object.mode_set(mode="OBJECT")
    out["cases"] = cases


def collections(out):
    """The walk: what was called, and the collections after it."""
    walks = []
    for _ in range(12):
        ob, arm = make(6)
        bpy.ops.object.mode_set(mode="OBJECT")
        for c in list(arm.collections_all):
            arm.collections.remove(c)
        steps = []
        for _ in range(90):
            all_ = arm.collections_all
            pick = lambda: R.randrange(len(all_))
            name = R.choice(["", "Spine", "Spine.001", "Hände", "x" * 70, "ü" * 40, "Arm"])
            what = R.choice(["new"] * 4 + ["remove", "move", "number", "parent", "parent", "name", "visible", "visible", "solo",
                             "expanded", "active", "assign", "assign", "assign", "unassign"]) if len(all_) else "new"
            if what == "new":
                a = [name, pick() if len(all_) and R.random() < 0.6 else -1]
                arm.collections.new(a[0], parent=all_[a[1]] if a[1] >= 0 else None)
            elif what == "remove":
                a = [pick()]
                arm.collections.remove(all_[a[0]])
            elif what == "move":
                a = [pick(), pick()]
                try:
                    arm.collections.move(a[0], a[1])
                except RuntimeError:
                    pass
            elif what == "number":
                a = [pick(), R.randint(0, 4)]
                try:
                    all_[a[0]].child_number = a[1]
                except (RuntimeError, TypeError):
                    pass
            elif what == "parent":
                a = [pick(), R.choice([-1, pick()])]
                try:
                    all_[a[0]].parent = all_[a[1]] if a[1] >= 0 else None
                except (RuntimeError, TypeError):
                    pass
            elif what == "name":
                a = [pick(), name]
                all_[a[0]].name = name
            elif what in ("visible", "solo", "expanded"):
                a = [pick(), int(R.random() < 0.5)]
                setattr(all_[a[0]], "is_" + what, bool(a[1]))
            elif what == "active":
                a = [R.choice([-1, pick()])]
                arm.collections.active_index = a[0]
            else:
                a = [pick(), R.randrange(len(arm.bones))]
                a.append(int(getattr(all_[a[0]], what)(arm.bones[a[1]])))
            steps.append({
                "do": what, "args": a, "colls": dump_colls(arm),
                "members": [[b.name for b in c.bones] for c in arm.collections_all],
                "of": [[c.name for c in b.collections] for b in arm.bones],
            })
        walks.append({"bones": [b.name for b in arm.bones], "steps": steps})
    out["walks"] = walks


def main():
    mode, path = sys.argv[sys.argv.index("--") + 1:][:2]
    out = {"blender": bpy.app.version_string}
    {"edit": edit, "collections": collections}[mode](out)
    with open(path, "wb") as f, gzip.GzipFile(filename="", fileobj=f, mode="wb", mtime=0) as g:
        g.write(json.dumps(out, separators=(",", ":"), ensure_ascii=False).encode())
    print("armature_reference:", mode, sum(len(v) for v in out.values() if isinstance(v, list)))


main()
