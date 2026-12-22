# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""Which regions a change of a property has drawn again, from the property to the region, by Blender.

blender.exe -b --factory-startup --python tools/notifiers_reference.py -- OUT_DIR

Opens crates/makesrna/tests/data/v503_everything.blend, once for each object of SETS with one tab of the
Properties editor, each in a Blender of its own. The regions of the Outliner, the Properties and the 3D
View are laid out and drawn into memory as in draw_ui.py, which subscribes them to messages (the 3D view's
main region without its drawing). Then every property that can be written, one of each kind of data, is
set from Python to another value and back, and after both Blender's own `wm_event_do_notifiers` runs.
notifiers.json: `results` are `ARegionRuntime::do_draw` of the regions of a set (1 draw, 4 draw without a
new layout), `sets[].subjects[].props` [name, new value, old value, result, result after the old value].
`crashed` are changes this Blender doesn't survive without a window.
"""

import ctypes
import json
import os
import struct
import subprocess
import sys
from ctypes import c_int16, c_uint64, c_void_p as P

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from draw_ui import Drawn  # noqa: E402

FILE = os.path.join(HERE, "..", "crates", "makesrna", "tests", "data", "v503_everything.blend")
EDITORS = {"VIEW_3D": 1, "OUTLINER": 3, "PROPERTIES": 4}
CODES = {"OBJECT": "OB", "SCENE": "SC", "SCREEN": "SR", "WORKSPACE": "WS", "MATERIAL": "MA", "WORLD": "WO", "MESH": "ME",
         "CURVE": "CU", "LIGHT": "LA", "CAMERA": "CA", "ARMATURE": "AR", "META": "MB", "LATTICE": "LT", "SPEAKER": "SK",
         "LIGHT_PROBE": "LP", "GREASEPENCIL": "GD", "GREASEPENCIL_V3": "GP", "CURVES": "CV", "POINTCLOUD": "PT", "VOLUME": "VO", "KEY": "KE",
         "COLLECTION": "GR", "TEXTURE": "TE", "NODETREE": "NT", "PARTICLE": "PA", "IMAGE": "IM", "ACTION": "AC", "FONT": "VF",
         "TEXT": "TX", "BRUSH": "BR", "MASK": "MS", "LINESTYLE": "LS", "PALETTE": "PL", "MOVIECLIP": "MC", "SOUND": "SO",
         "LIBRARY": "LI", "ANNOTATION": "GD", "CACHEFILE": "CF", "PAINTCURVE": "PC", "WINDOWMANAGER": "WM"}
# Changing these changes the window rather than what it shows, or runs what was typed.
SKIP = {("Area", "type"), ("Area", "ui_type"), ("Screen", "name"), ("ID", "session_uid")}
# Not the file's data.
NOT_DATA = (bpy.types.Depsgraph, bpy.types.ImagePreview)
DEPTH = 4

ob = lambda name: bpy.data.objects[name]
space = lambda kind: next(a for a in bpy.context.window_manager.windows[0].screen.areas if a.type == kind).spaces[0]
main = lambda name: [lambda: ob(name)]
# (active object, tab, the data whose properties are set)
SETS = [
    ("Full", "OBJECT", [lambda: space("VIEW_3D"), lambda: space("VIEW_3D").region_3d]),
    ("Full", "OBJECT", [lambda: space("OUTLINER"), lambda: space("PROPERTIES")]),
    ("Full", "TOOL", [lambda: bpy.context.workspace]),
    ("Full", "TOOL", [lambda: bpy.context.scene.tool_settings]),
    ("Full", "RENDER", [lambda: bpy.context.scene]),
    ("Full", "OUTPUT", [lambda: bpy.context.scene]),
    ("Full", "SCENE", [lambda: bpy.context.scene]),
    ("Full", "VIEW_LAYER", [lambda: bpy.context.view_layer]),
    ("Full", "OBJECT", [lambda: bpy.context.view_layer.layer_collection, lambda: bpy.data.collections[0]]),
    ("Full", "WORLD", [lambda: bpy.context.scene.world]),
    ("Full", "MATERIAL", [lambda: next(m for m in bpy.data.materials if m.node_tree)]),
    ("Full", "TEXTURE", [lambda: bpy.data.textures[0]]),
    ("Particles", "PARTICLES", [lambda: ob("Particles").particle_systems[0], lambda: bpy.data.particles[0]]),
    ("Constraints", "CONSTRAINT", [lambda: ob("Constraints")]),
    ("Modifiers mesh", "MODIFIER", [lambda: ob("Modifiers mesh")]),
    ("Modifiers curve", "MODIFIER", [lambda: ob("Modifiers curve")]),
    ("Modifiers pencil", "MODIFIER", [lambda: ob("Modifiers pencil")]),
    ("Physics", "PHYSICS", [lambda: ob("Physics")]),
    ("Full", "OBJECT", [lambda: ob("Full")]),
    ("Armature", "BONE", [lambda: ob("Armature").pose]),
]
SETS += [(name, "DATA", [lambda name=name: ob(name).data]) for name in (
    "Full", "Armature", "Camera", "Curve", "Text", "Surface", "Meta", "Lattice", "Light", "Light AREA", "Light SPOT", "Light SUN",
    "Speaker", "Probe PLANE", "Probe SPHERE", "Probe VOLUME", "Pencil", "Hair", "Points", "Volume")]
SETS += [("Empty IMAGE", "DATA", main("Empty IMAGE")), ("Full", "DATA", [lambda: ob("Full").data.shape_keys])]


def esc(s):
    return s.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n")


def write(p, v):
    """A value as crates/makesrna/tests/writes.rs reads it, or [code, name] for an ID."""
    many = list(v) if getattr(p, "is_array", False) else [v]
    if p.type == "BOOLEAN":
        return ",".join(str(int(x)) for x in many)
    if p.type == "INT":
        return ",".join(str(x) for x in many)
    if p.type == "FLOAT":
        return ",".join(struct.pack(">f", x).hex() for x in many)
    if p.type == "STRING":
        return esc(v)
    if p.type == "ENUM":
        return ",".join(sorted(v)) if p.is_enum_flag else v
    return [CODES[v.id_type], v.name] if v else None


def flat(v):
    return [y for x in v for y in flat(x)] if hasattr(v, "__iter__") else [v]


def other(p, v):
    """Another value for the property, or None."""
    if p.type == "BOOLEAN":
        return [not x if n == 0 else x for n, x in enumerate(v)] if p.is_array else not v
    if p.type in ("INT", "FLOAT"):
        x = v[0] if p.is_array else v
        low, high = p.soft_min, p.soft_max
        if p.type == "INT":
            new = x + 1 if x < high else x - 1
        else:
            step = min(0.25, (high - low) / 4 if high > low else 0.25)
            new = x + step if x + step <= high else x - step
        return [new, *list(v)[1:]] if p.is_array else new
    if p.type == "STRING":
        return v + "x"
    if p.type == "ENUM":
        ids = [i.identifier for i in p.enum_items if i.identifier]
        if p.is_enum_flag:
            return v ^ {ids[0]} if ids else None
        after = ids[ids.index(v) + 1:] if v in ids else []
        return next(iter(after or ids), None)
    return None


def walk(root, path, depth, seen, out):
    """[(data, path)] of all data below `root` that belongs to its ID, one of each kind."""
    kind = root.bl_rna.identifier
    if depth and kind in seen:
        return
    seen.add(kind)
    out.append((root, path))
    if depth >= DEPTH:
        return
    for p in root.bl_rna.properties:
        if p.identifier in ("rna_type", "bl_rna") or p.is_runtime or p.type not in ("POINTER", "COLLECTION"):
            continue
        try:
            v = getattr(root, p.identifier)
        except Exception:
            continue
        here = path + ("." if path else "") + p.identifier
        if p.type == "POINTER":
            if v is not None and not isinstance(v, (bpy.types.ID, *NOT_DATA)) and v.id_data == root.id_data:
                walk(v, here, depth + 1, seen, out)
            continue
        kinds = {}
        for n in range(min(len(v), 80)):
            x = v[n]
            if x is None or isinstance(x, bpy.types.ID) or x.id_data != root.id_data:
                continue
            name = x.bl_rna.identifier
            kinds[name] = kinds.get(name, 0) + 1
            if kinds[name] <= 1:
                walk(x, f"{here}[{n}]", depth + 1, seen, out)


def root_path(data):
    """The ID that has the data, and the path from it."""
    owner = data.id_data
    if owner == data:
        return owner, ""
    if isinstance(owner, bpy.types.Screen):
        for n, a in enumerate(owner.areas):
            s = a.spaces[0]
            if s == data:
                return owner, f"areas[{n}].spaces[0]"
            if a.type == "VIEW_3D" and s.region_3d == data:
                return owner, f"areas[{n}].spaces[0].region_3d"
    if isinstance(data, bpy.types.LayerCollection):
        return owner, bpy.context.view_layer.path_from_id() + ".layer_collection"
    return owner, data.path_from_id()


class Notified(Drawn):
    def __init__(self):
        super().__init__()
        f = self.i.function
        self.do = f("wm_event_do_notifiers", None, P)
        self.tag = f("ED_region_tag_redraw", None, P)
        self.nothing = ctypes.CFUNCTYPE(None, P, P)(lambda c, r: None)

    def place(self, region):
        """Where in ARegionRuntime `do_draw` is (see listeners_reference.py)."""
        runtime = self.d.get("ARegion", region, "runtime")
        self.tag(region)
        for at in range(runtime + 8, runtime + 1400, 2):
            v = c_int16.from_address(at)
            if v.value == 1:
                v.value = 0
                self.tag(region)
                if v.value == 1:
                    return at - runtime
                v.value = 1
        raise SystemExit("do_draw not found")

    def show(self):
        """Draws the three editors, for their regions to subscribe."""
        d = self.d
        for a in self.screen_areas():
            if d.get("ScrArea", a, "spacetype") not in EDITORS.values():
                continue
            self.area(a)
            if d.get("ScrArea", a, "spacetype") != EDITORS["VIEW_3D"]:
                continue
            region = next(r for r in self.regions(a) if d.get("ARegion", r, "regiontype") == 0)
            kind = c_uint64.from_address(d.get("ARegion", region, "runtime")).value
            draw = self.i.address["view3d_main_region_draw"]
            at = next(at for at in range(kind, kind + 400, 8) if c_uint64.from_address(at).value == draw)
            c_uint64.from_address(at).value = ctypes.cast(self.nothing, P).value
            self.ctx_area(self.c, a)
            self.ctx_region(self.c, region)
            self.offscreen(64, 64, lambda: self.draw(self.c, region))
            c_uint64.from_address(at).value = draw
            self.ctx_region(self.c, None)
            self.ctx_area(self.c, None)

    def notify(self):
        self.do(self.c)
        self.ctx_window(self.c, self.win)

    def watch(self):
        d, self.places, names = self.d, [], []
        for a in self.screen_areas():
            kind = d.get("ScrArea", a, "spacetype")
            if kind not in EDITORS.values():
                continue
            for r in self.regions(a):
                hidden = d.get("ARegion", r, "flag") & (1 | 2 | 1 << 10)
                if d.get("ARegion", r, "winx") <= 1 or d.get("ARegion", r, "winy") <= 1 or hidden:
                    continue
                self.places.append(c_int16.from_address(d.get("ARegion", r, "runtime") + self.do_draw))
                names.append([kind, d.get("ARegion", r, "regiontype")])
        return names

    def clear(self):
        for p in self.places:
            p.value = 0

    def result(self):
        out = [p.value for p in self.places]
        self.clear()
        return out


def one(out, n, skip):
    active, tab, roots = SETS[n]
    b = Notified()
    b.load(os.path.abspath(FILE))
    b.resize(1920, 1080, 1.0)
    b.ui_init()
    b.style_init()
    b.prepare()
    b.refresh()
    layer = bpy.context.view_layer
    layer.objects.active = ob(active)
    props = space("PROPERTIES")
    b.do_draw = b.place(b.regions(b.screen_areas()[0])[0])
    b.notify()
    b.area(next(a.as_pointer() for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "PROPERTIES"))
    props.context = tab
    b.notify()
    b.show()
    names = b.watch()
    b.notify()
    b.clear()
    done = {"active": active, "tab": props.bl_rna.properties["context"].enum_items[tab].value, "regions": names, "subjects": [],
            "skip": sorted(skip)}
    progress = open(os.path.join(out, f"set{n}.progress"), "w", encoding="utf-8")
    seen = set()
    for root in roots:
        try:
            top = root()
        except StopIteration:
            continue
        owner, start = root_path(top)
        code, found = CODES[owner.id_type], []
        walk(top, start, 0, seen, found)
        name = owner.name
        for data, path in found:
            kind, rows = data.bl_rna.identifier, []
            for p in data.bl_rna.properties:
                key = f"{kind}.{p.identifier}"
                if p.is_readonly or p.is_runtime or p.type == "COLLECTION" or key in skip or (kind, p.identifier) in SKIP:
                    continue
                progress.write(key + "\n")
                progress.flush()
                try:
                    old = getattr(data, p.identifier)
                    if getattr(p, "is_array", False):
                        old = flat(old)
                    elif p.type == "ENUM" and p.is_enum_flag:
                        old = set(old)
                    if p.type == "POINTER" and (old is None or not isinstance(old, bpy.types.ID)):
                        continue
                    if p.type == "ENUM" and not p.is_enum_flag and old == "":
                        continue
                    new = other(p, old)
                    if new is None and p.type != "POINTER":
                        continue
                    texts = [write(p, new), write(p, old)]
                    dims = [x for x in getattr(p, "array_dimensions", ()) if x]
                    shape = lambda v: v if len(dims) < 2 else [v[i:i + dims[1]] for i in range(0, len(v), dims[1])]
                    setattr(data, p.identifier, shape(new))
                except (TypeError, ValueError, AttributeError, RuntimeError, KeyError):
                    b.notify()
                    b.clear()
                    continue
                b.notify()
                first = b.result()
                try:
                    setattr(data, p.identifier, shape(old))
                except (TypeError, ValueError, AttributeError, RuntimeError):
                    texts[1] = False
                b.notify()
                rows.append([p.identifier, *texts, first, b.result()])
            if rows:
                done["subjects"].append({"id": [code, name], "path": path, "type": kind, "props": rows})
    with open(os.path.join(out, f"set{n}.json"), "w", encoding="utf-8") as f:
        json.dump(done, f)
    sys.stdout.flush()
    os._exit(0)


def main_():
    args = sys.argv[sys.argv.index("--") + 1:]
    out = args[0]
    if len(args) > 1:
        return one(out, int(args[1]), set(json.loads(args[2])))
    sets, results, index, crashed = [], [], {}, []
    for n in range(len(SETS)):
        skip, before = [], None
        # Those done before are kept: remove a set's file to have it made again.
        while not os.path.exists(os.path.join(out, f"set{n}.json")):
            for end in ("json", "progress"):
                path = os.path.join(out, f"set{n}.{end}")
                if os.path.exists(path):
                    os.remove(path)
            log = open(os.path.join(out, f"set{n}.log"), "w")
            try:
                subprocess.run([bpy.app.binary_path, "-b", "--factory-startup", "-noaudio", "--python-exit-code", "1", "--python",
                                os.path.abspath(__file__), "--", out, str(n), json.dumps(skip)], stdout=log, stderr=log, timeout=240)
            except subprocess.TimeoutExpired:
                pass
            last = None
            if os.path.exists(os.path.join(out, f"set{n}.json")):
                break
            if os.path.exists(os.path.join(out, f"set{n}.progress")):
                with open(os.path.join(out, f"set{n}.progress"), encoding="utf-8") as f:
                    last = (f.read().split() or [None])[-1]
            if last is None or last == before or len(skip) > 25:
                print("set", n, SETS[n][:2], "NOT DONE", last, flush=True)
                break
            skip.append(last)
            before = last
        if not os.path.exists(os.path.join(out, f"set{n}.json")):
            continue
        with open(os.path.join(out, f"set{n}.json"), encoding="utf-8") as f:
            done = json.load(f)
        crashed += done.pop("skip")
        count = 0
        for s in done["subjects"]:
            for row in s["props"]:
                for k in (3, 4):
                    key = tuple(row[k])
                    if key not in index:
                        index[key] = len(results)
                        results.append(list(key))
                    row[k] = index[key]
                    count += len(key)
        print("set", n, SETS[n][:2], len(done["subjects"]), "data", sum(len(s["props"]) for s in done["subjects"]), "properties",
              count, "checks", "crashed", skip or "", flush=True)
        sets.append(done)
    with open(os.path.join(out, "notifiers.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump({"results": results, "crashed": sorted(set(crashed)), "sets": sets}, f, separators=(",", ":"), ensure_ascii=False)
        f.write("\n")


if __name__ == "__main__":
    main_()
