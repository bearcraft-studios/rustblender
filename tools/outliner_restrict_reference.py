# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""Fixtures for ctrl-click and shift-click on the Outliner's restriction columns
(space_outliner/outliner_draw.cc 260-735), written by Blender.

blender.exe -b --factory-startup --python tools/outliner_restrict_reference.py -- OUT_DIR

Writes v503_restrict.blend (nested collections of which one is shown twice and one excluded, objects
with parents in other collections, one in two collections, meshes, empties, a light and a camera; the
Outliner shows every column) and restrict.json: clicks on the columns one after the other, each
column of objects and of collections at least six times plain, with ctrl, with shift and with both. A click does what the interface does for a toggle: the RNA value set and its
update run (what the Python property does), then the button's function (`UI_but_func_set`), which is
Blender's own `outliner__object_set_flag_recursive_fn` and the others, called with the window's event
state holding the modifiers. After each: the view layer's bases with their flags, the layer
collections' flags, the objects' visibility flags, and what the depsgraph shows.
"""

import ctypes
import json
import os
import random
import sys

import bpy
import zstandard

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from blender_internals import Dna  # noqa: E402
from dump_screens import Blender  # noqa: E402
from outliner_select_reference import P, Referee, TE_NAME, TE_XS, TE_YS, UNIT  # noqa: E402

TE_FLAG, TE_IDCODE, TE_DIRECT = 64, 70, 88
TE_CHILD_NOT_IN_COLLECTION, TSE_LAYER_COLLECTION, ID_OB = 1 << 6, 38, 0x424F
EV_MODIFIER = 42
V2D_SCROLL_WIDTH = 0.45 * UNIT + 2.0
OBJECT_BASES, BASACT, BASE_OBJECT, BASE_FLAG, FLAG_FROM_COLLECTION, RUNTIME_FLAG = 88, 112, 16, 36, 38, 34

# From the right: indirect only, holdout, render, viewport, hide, select, enable.
COLUMNS = {"indirect_only": 1, "holdout": 2, "render": 3, "viewport": 4, "hide": 5, "select": 6, "enable": 7}
OBJECT_COLUMNS = {"hide": ("base", "hide_viewport"), "select": ("object", "hide_select"),
                  "viewport": ("object", "hide_viewport"), "render": ("object", "hide_render"),
                  "holdout": ("object", "is_holdout"), "indirect_only": ("object", "visible_camera")}
# column: (owner, property, the function's name, its property name)
LAYER_COLUMNS = {"enable": ("layer", "exclude"), "hide": ("layer", "hide_viewport"),
                 "holdout": ("layer", "holdout"), "indirect_only": ("layer", "indirect_only"),
                 "viewport": ("collection", "hide_viewport"), "render": ("collection", "hide_render"),
                 "select": ("collection", "hide_select")}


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
    for name, parent in [("A", None), ("B", "A"), ("C", "B"), ("D", "B"), ("E", None), ("F", "E"), ("G", None),
                         ("X", None)]:
        made[name] = bpy.data.collections.new(name)
        (made[parent] if parent else scene.collection).children.link(made[name])
    made["E"].children.link(made["B"])
    objects = {}
    for name, coll, kind in [("In A", "A", "mesh"), ("In B", "B", "empty"), ("In C", "C", "empty"),
                             ("Kid", "C", "mesh"), ("In D", "D", "mesh"), ("In E", "E", "empty"),
                             ("In F", "F", "mesh"), ("Mesh G", "G", "mesh"), ("Lamp", "G", "light"),
                             ("Kid2", "X", "mesh")]:
        if kind == "mesh":
            data = bpy.data.meshes.new("M " + name)
            data.from_pydata([(0, 0, 0), (1, 0, 0), (0, 1, 0)], [], [(0, 1, 2)])
        elif kind == "light":
            data = bpy.data.lights.new("L " + name, "POINT")
        else:
            data = None
        objects[name] = bpy.data.objects.new(name, data)
        made[coll].objects.link(objects[name])
    cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    scene.collection.objects.link(cam)
    objects["In D"].parent = objects["In A"]
    objects["Kid"].parent = objects["In D"]
    objects["Kid2"].parent = objects["In A"]
    made["F"].objects.link(objects["In A"])
    bpy.context.view_layer.layer_collection.children["X"].exclude = True
    # The Outliner in the big area, for all lines to be inside it, and the 3D view in the small one.
    areas = {area.type: area for area in bpy.context.screen.areas}
    areas["VIEW_3D"].type, areas["OUTLINER"].type = "OUTLINER", "VIEW_3D"
    for area in bpy.context.screen.areas:
        if area.type == "OUTLINER":
            for c in ("enable", "hide", "select", "viewport", "render", "holdout", "indirect_only"):
                setattr(area.spaces[0], "show_restrict_column_" + c, True)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=False)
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


def state(layer, d):
    at = layer.as_pointer()
    names = {ob.as_pointer(): ob.name for ob in bpy.data.objects}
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
    lcs = list(walk(layer.layer_collection))
    return {
        "bases": bases, "active": active,
        "runtime": [short(lc.as_pointer() + RUNTIME_FLAG) for lc in lcs],
        "active_lc": [lc.as_pointer() for lc in lcs].index(layer.active_layer_collection.as_pointer()),
        "shown": sorted(shown, key=lambda s: json.dumps(s, separators=(",", ":"))),
        "flags": [[d.get("LayerCollection", lc.as_pointer(), "flag"), d.get("Collection", lc.collection.as_pointer(), "flag")]
                  for lc in lcs],
        "objects": sorted([ob.name, d.get("Object", ob.as_pointer(), "visibility_flag")] for ob in bpy.data.objects),
    }


class Clicks(Referee):
    def __init__(self, b):
        super().__init__(b)
        self.dd = Dna("LayerCollection", "Collection", "Object")
        self.names = {}
        self.tot_rect_set = b.i.function("ui::view2d_totRect_set", None, P, ctypes.c_int, ctypes.c_int)

    def draw(self):
        """With the end of `draw_outliner`: the view takes the tree's size and is moved inside it. All lines
        fit, so that the width isn't looked at."""
        super().draw()
        v2d = self.region.as_pointer() + self.d.members["ARegion"]["v2d"][0]
        self.tot_rect_set(v2d, 10 * UNIT, len(self.shown) * UNIT + int(V2D_SCROLL_WIDTH) + 2)
        self.place()

    def function(self, name):
        key = "blender::ed::outliner::" + name
        if key not in self.names:
            self.names[key] = self.b.i.static_function("outliner_draw", key, None, P, P, P)
        return self.names[key]

    def candidates(self):
        out = []
        for path, te in self.lines():
            kind = self.d.get("TreeStoreElem", self.store(te), "type")
            if te not in self.shown:
                continue
            idcode = ctypes.c_int16.from_address(te + TE_IDCODE).value
            flag = ctypes.c_int32.from_address(te + TE_FLAG).value
            if kind == 0 and idcode == ID_OB and not flag & TE_CHILD_NOT_IN_COLLECTION:
                ob = bpy.data.objects[path.split("/")[-1]]
                cols = [c for c in OBJECT_COLUMNS if c != "indirect_only" or ob.type in {"MESH", "CURVE", "SURFACE", "FONT", "META", "POINTCLOUD", "VOLUME", "CURVES"}]
                out += [(path, te, "object", c) for c in cols]
            elif kind == TSE_LAYER_COLLECTION:
                out += [(path, te, "layer", c) for c in LAYER_COLLECTIONS_COLUMNS]
        return out

    def xy_of(self, te, column):
        r = self.region
        v2d = r.as_pointer() + self.d.members["ARegion"]["v2d"][0]
        cur = self.d.get("View2D", v2d, "cur")
        vx = int(cur[1] - (COLUMNS[column] * UNIT + V2D_SCROLL_WIDTH)) + UNIT // 2
        vy = ctypes.c_int.from_address(te + TE_YS).value + UNIT // 2
        xy = [r.x + int(round(vx - cur[0])), r.y + int(round(vy - cur[2]))]
        if not (r.x <= xy[0] < r.x + r.width and r.y <= xy[1] < r.y + r.height):
            raise SystemExit(f"{column} is outside the region")
        return xy

    def press(self, path, te, kind, column, mods):
        """The toggle (value set, update), then the button's function with the modifiers held."""
        ctrl, shift = "ctrl" in mods, "shift" in mods
        poin = ctypes.c_uint64.from_address(te + TE_DIRECT).value
        if kind == "object":
            ob = bpy.data.objects[path.split("/")[-1]]
            owner, prop = OBJECT_COLUMNS[column]
            if owner == "base":
                ob.hide_set(not ob.hide_get())
                func, poin = "outliner__base_set_flag_recursive_fn", poin
            else:
                setattr(ob, prop, not getattr(ob, prop))
                func, poin = "outliner__object_set_flag_recursive_fn", ob.as_pointer()
        else:
            lc = next(lc for lc in walk(bpy.context.view_layer.layer_collection) if lc.as_pointer() == poin)
            owner, prop = LAYER_COLUMNS[column]
            target = lc if owner == "layer" else lc.collection
            setattr(target, prop, not getattr(target, prop))
            func = ("view_layer__layer_collection_set_flag_recursive_fn" if owner == "layer"
                    else "view_layer__collection_set_flag_recursive_fn")
        ctypes.c_uint8.from_address(ctypes.addressof(self.event) + EV_MODIFIER).value = (1 if shift else 0) | (2 if ctrl else 0)
        name = ctypes.create_string_buffer(prop.encode())
        with self.override():
            self.function(func)(self.b.c, poin, ctypes.addressof(name))
        ctypes.c_uint8.from_address(ctypes.addressof(self.event) + EV_MODIFIER).value = 0


LAYER_COLLECTIONS_COLUMNS = list(LAYER_COLUMNS)


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    path = os.path.join(out, "v503_restrict.blend")
    make(path)
    b = Blender()
    ref = Clicks(b)
    ref.open(path)
    rng = random.Random(11)
    steps = []
    try:
        kinds = [("object", c) for c in OBJECT_COLUMNS] + [("layer", c) for c in LAYER_COLUMNS]
        todo = [(k, c, m) for k, c in kinds for m in ("", "ctrl", "shift", "ctrl shift")] * 6
        rng.shuffle(todo)
        while todo:
            ref.draw()
            there = ref.candidates()
            # With everything excluded no object has a line: a collection is shown again first.
            at = next((i for i, t in enumerate(todo) if any(c[2:] == t[:2] for c in there)), None)
            kind, column, mods = todo.pop(at) if at is not None else ("layer", "enable", "")
            line, te = rng.choice([c[:2] for c in there if c[2:] == (kind, column)])
            xy = ref.xy_of(te, column)
            ref.press(line, te, kind, column, mods)
            bpy.context.view_layer.update()
            steps.append({"line": line, "kind": kind, "part": column, "mods": mods, "xy": xy, "state": state(ref.win.view_layer, ref.dd)})
    finally:
        ref.close()
    with open(os.path.join(out, "restrict.json"), "w", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "file": "tests/data/v503_restrict.blend", "steps": steps}, f,
                  separators=(",", ":"))
        f.write("\n")


if __name__ == "__main__":
    main()
