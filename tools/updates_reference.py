# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""What follows a change made through RNA, in Blender: for app/src/program/updates.rs.

blender.exe -b --factory-startup --python tools/updates_reference.py -- OUT_DIR

Writes v503_updates.blend, a scene of nested collections (one shown twice) with a parent and child, an
animated object, meshes and an instance of a collection, opens it again and makes 400 changes one after
the other. v503_updates.json has after each the bases of the view layer in their order with their flags
and the runtime flags of its collections (read from memory, the structs being the file's), the active
base and collection, and the visible objects of the depsgraph with where they are (in thousandths).
The names of folders are blanked in the file.
"""

import ctypes
import json
import os
import random
import sys

import bpy
import zstandard

LAYER = ["exclude", "holdout", "indirect_only", "hide_viewport"]
COLLECTION = ["hide_select", "hide_viewport", "hide_render"]
OBJECT = ["hide_viewport", "hide_select", "hide_render", "show_instancer_for_viewport"]

# Where members are in ViewLayer, Base and LayerCollection.
OBJECT_BASES, BASACT, BASE_OBJECT, BASE_FLAG, FLAG_FROM_COLLECTION, RUNTIME_FLAG = 88, 112, 16, 36, 38, 34


def walk(lc):
    yield lc
    for child in lc.children:
        yield from walk(child)


def pointer(at):
    return ctypes.c_uint64.from_address(at).value


def short(at):
    return ctypes.c_int16.from_address(at).value


def make(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    made = {}
    for name, parent in [("A", None), ("B", "A"), ("C", "B"), ("D", "B"), ("E", None), ("F", "E"), ("G", None)]:
        made[name] = bpy.data.collections.new(name)
        (made[parent] if parent else scene.collection).children.link(made[name])
        data = bpy.data.meshes.new("Mesh " + name) if name in "DG" else None
        if data:
            data.from_pydata([(0, 0, 0), (1, 0, 0), (0, 1, 0)], [], [(0, 1, 2)])
        ob = bpy.data.objects.new("In " + name, data)
        ob.location = (ord(name) - 64, 0, 1)
        made[name].objects.link(ob)
    made["E"].children.link(made["B"])
    bpy.data.objects["In D"].parent = bpy.data.objects["In A"]
    # One that two collections have.
    made["F"].objects.link(bpy.data.objects["In A"])
    inst = bpy.data.objects.new("Inst", None)
    inst.instance_collection = made["G"]
    inst.location = (0, 5, 0)
    made["A"].objects.link(inst)
    anim = bpy.data.objects.new("Anim", None)
    scene.collection.objects.link(anim)
    for frame in (1, 11):
        anim.location.x = frame - 1
        anim.keyframe_insert("location", index=0, frame=frame)
    for name in ("In A", "In C", "In D", "In G", "Anim"):
        bpy.data.objects[name].select_set(True)
    bpy.context.view_layer.objects.active = bpy.data.objects["In C"]
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=False)


def blank(path):
    with open(path, "rb") as f:
        data = f.read()
    home = os.path.expanduser("~")
    for folder in (os.path.dirname(os.path.abspath(path)), home):
        for name in {folder, folder.replace("\\", "/")}:
            data = data.replace(name.encode(), b"x" * len(name.encode()))
    if os.path.basename(home).lower().encode() in data.lower():
        raise SystemExit("the user's folder is still named in the file")
    with open(path, "wb") as f:
        f.write(zstandard.ZstdCompressor(level=19).compress(data))


def state(layer, names):
    at = layer.as_pointer()
    bases, base, active = [], pointer(at + OBJECT_BASES), None
    while base:
        name = names[pointer(base + BASE_OBJECT)]
        if base == pointer(at + BASACT):
            active = name
        bases.append([name, short(base + BASE_FLAG), short(base + FLAG_FROM_COLLECTION)])
        base = pointer(base)
    shown = []
    for i in bpy.context.evaluated_depsgraph_get().object_instances:
        if i.show_self:
            place = [int(round(v * 1000)) for v in i.matrix_world.translation]
            shown.append([i.object.name, i.is_instance, place])
    lcs = [lc.as_pointer() for lc in walk(layer.layer_collection)]
    return {
        "bases": bases, "active": active,
        "runtime": [short(p + RUNTIME_FLAG) for p in lcs],
        "active_lc": lcs.index(layer.active_layer_collection.as_pointer()),
        "shown": sorted(shown, key=lambda s: json.dumps(s, separators=(",", ":"))),
    }


def change(rng, scene, layer, names):
    lcs = list(walk(layer.layer_collection))
    kind = rng.choice(["layer"] * 6 + ["collection"] * 3 + ["object"] * 5 + ["scene", "activate"])
    value = rng.random() < 0.5
    if kind == "scene":
        target, prop, value = "Scene", "frame_current", rng.randrange(1, 12)
        scene.frame_current = value
    elif kind == "object":
        target = rng.choice(sorted(names.values()))
        prop = rng.choice(OBJECT + ["location", "instance_type"])
        if prop == "location":
            value = [rng.randrange(-20, 20) / 4 for _ in range(3)]
        elif prop == "instance_type":
            target, value = "Inst", rng.choice(["NONE", "COLLECTION"])
        setattr(bpy.data.objects[target], prop, value)
    else:
        target = rng.randrange(len(lcs))
        lc = lcs[target]
        if kind == "activate":
            kind, prop, value = "layer", "activate", True
            layer.active_layer_collection = lc
        elif kind == "layer":
            # Excluding is the one with rules of its own.
            prop = rng.choice(LAYER + ["exclude"] * 2)
            setattr(lc, prop, value)
        else:
            prop = rng.choice(COLLECTION)
            setattr(lc.collection, prop, value)
    return {"kind": kind, "target": target, "prop": prop, "value": value}


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    path = os.path.join(out, "v503_updates.blend")
    make(path)
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    scene, layer = bpy.context.scene, bpy.context.view_layer
    names = {ob.as_pointer(): ob.name for ob in bpy.data.objects}
    rng = random.Random(7)
    lines = []
    for _ in range(400):
        step = change(rng, scene, layer, names)
        layer.update()
        lines.append(json.dumps(step | state(layer, names), separators=(",", ":")))
    with open(os.path.join(out, "v503_updates.json"), "w", newline="\n") as f:
        f.write("[\n" + ",\n".join(lines) + "\n]\n")
    blank(path)


main()
