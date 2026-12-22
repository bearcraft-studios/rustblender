# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""What the listeners of the Outliner, 3D View and Properties do with every notifier, written by Blender.

blender.exe -b --factory-startup --python tools/listeners_reference.py -- OUT_DIR

Blender's own listeners are called with every category, every `ND_` number, the subtypes they read and the
actions 0 to 11, on clean regions, for each setting they look at. A result is `ARegionRuntime::do_draw` of
the region (of an area's listener: of its window region, that of its header 10 bits higher) and:
64 the area's refresh, 128 the paint cursor, 256 `RV3D_GPULIGHT_UPDATE`, 512 the Properties' preview.
listeners.json: `rows` are the results of the 12 actions, `notes` the row of each number of `data`, by
"category.subtype"; what is all zero is left out. `special` are notifiers with a reference.
"""

import ctypes
import json
import os
import sys
from ctypes import c_int, c_int16, c_uint64, c_void_p as P

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from blender_internals import Dna, Internals  # noqa: E402

ACTIONS = 12
CATEGORIES = range(1, 31)
NC_SCENE, NC_SPACE, NC_CAMERA = 5, 16, 25
SUBTYPES = {NC_SCENE: (0, 24), NC_SPACE: (0, 16, 17)}
LOCAL_MAYBE_EMPTY = 1 << 2


class Notifier(ctypes.Structure):
    _fields_ = [("next", P), ("prev", P), ("window", P), ("category", ctypes.c_uint), ("data", ctypes.c_uint),
                ("subtype", ctypes.c_uint), ("action", ctypes.c_uint), ("reference", P)]


class RegionParams(ctypes.Structure):
    _fields_ = [("window", P), ("area", P), ("region", P), ("notifier", P), ("scene", P)]


class AreaParams(ctypes.Structure):
    _fields_ = [("window", P), ("area", P), ("notifier", P), ("scene", P), ("bmain", P)]


i = Internals()
d = Dna("ScrArea", "ARegion", "SpaceOutliner", "View3D", "View3D_Runtime", "View3DShading", "RegionView3D", "SpaceProperties")
window = bpy.context.window_manager.windows[0]
scene = bpy.context.scene
tag_redraw = i.function("ED_region_tag_redraw", None, P)
tag_cursor = i.function("ED_region_tag_redraw_cursor", None, P)


def area_of(kind):
    return next(a for a in window.screen.areas if a.type == kind)


def region_of(area, kind):
    return next(r for r in area.regions if r.type == kind).as_pointer()


def place_of(tag, region):
    """Where in ARegionRuntime the short is that `tag` sets to 1."""
    runtime = d.get("ARegion", region, "runtime")
    tag(region)
    found = []
    for at in range(runtime + 8, runtime + 1400, 2):
        v = c_int16.from_address(at)
        if v.value == 1:
            v.value = 0
            tag(region)
            if v.value == 1:
                found.append(at - runtime)
            v.value = 1
    # `ED_region_tag_redraw` sets the bool `do_ime` too, two members on.
    if len(found) not in (1, 2):
        raise SystemExit(f"do_draw: {found}")
    return found[0]


# Every `ND_` number there is (WM_types.hh), some that share bits with `ND_GPENCIL_EDITMODE` and one there isn't.
DATA = [*range(0, 36), 40, 41, 45, 50, 51, *range(70, 78), 85, 90, 91, 92, 95, 101, 200]
some = region_of(area_of("OUTLINER"), "WINDOW")
DO_DRAW, CURSOR = place_of(tag_redraw, some), place_of(tag_cursor, some)

note = Notifier()
rows, row_index = [], {}


class Listener:
    def __init__(self, function, area, region=None):
        a = area.as_pointer()
        self.area = a
        runtime = lambda r: d.get("ARegion", r, "runtime")
        if region:
            self.params = RegionParams(window.as_pointer(), a, region, ctypes.addressof(note), scene.as_pointer())
            r = runtime(region)
            shorts = [(r + DO_DRAW, 1), (r + CURSOR, 128)]
        else:
            self.params = AreaParams(window.as_pointer(), a, ctypes.addressof(note), scene.as_pointer(),
                                     bpy.data.as_pointer())
            shorts = [(runtime(region_of(area, "WINDOW")) + DO_DRAW, 1), (runtime(region_of(area, "HEADER")) + DO_DRAW, 1024)]
        shorts.append((a + d.members["ScrArea"]["do_refresh"][0], 64))
        space = area.spaces[0].as_pointer()
        if area.type == "PROPERTIES":
            shorts.append((space + d.members["SpaceProperties"]["preview"][0], 512))
        self.rflag = None
        if area.type == "VIEW_3D":
            rv3d = d.get("ARegion", region_of(area, "WINDOW"), "regiondata")
            self.rflag = c_int16.from_address(rv3d + d.members["RegionView3D"]["rflag"][0])
        self.shorts = [(c_int16.from_address(at), scale) for at, scale in shorts]
        self.function = function
        self.at = ctypes.addressof(self.params)

    def call(self, category, data, subtype, action, reference=None):
        for v, _ in self.shorts:
            v.value = 0
        if self.rflag is not None:
            self.rflag.value &= ~16
        note.category, note.data, note.subtype, note.action = category << 24, data << 16, subtype << 8, action
        note.reference = reference
        self.function(self.at)
        out = sum(v.value * scale for v, scale in self.shorts)
        return out + (256 if self.rflag is not None and self.rflag.value & 16 else 0)

    def all(self):
        out = {}
        for c in CATEGORIES:
            for s in SUBTYPES.get(c, (0,)):
                ids = []
                for n in DATA:
                    row = tuple(self.call(c, n, s, a) for a in range(ACTIONS))
                    if row not in row_index:
                        row_index[row] = len(rows)
                        rows.append(row)
                    ids.append(row_index[row])
                out[f"{c}.{s}"] = ids
        zero = row_index.get((0,) * ACTIONS)
        return {k: v for k, v in out.items() if any(n != zero for n in v)}


def static(module, space, name):
    return i.static_function(module, f"blender::{space}{name}", None, P)


configs, special = [], []


def record(listener, name, **settings):
    configs.append({"listener": name, "settings": settings, "notes": listener.all()})


# The Outliner.
area = area_of("OUTLINER")
space = area.spaces[0].as_pointer()
main = Listener(static("space_outliner", "ed::outliner::", "outliner_main_region_listener"), area, region_of(area, "WINDOW"))
for vis in range(17):
    for mode, state in ((0, 0), (1, 0), (0, 3), (0, 4)):
        for k, v in (("outlinevis", vis), ("lib_override_view_mode", mode), ("filter_state", state)):
            d.set("SpaceOutliner", space, k, v)
        record(main, "outliner_main", outlinevis=vis, lib_override_view_mode=mode, filter_state=state)
head = Listener(static("space_outliner", "ed::outliner::", "outliner_header_region_listener"), area, region_of(area, "HEADER"))
record(head, "outliner_header")
generic = Listener(i.function("ED_region_do_listen", None, P), area_of("PROPERTIES"), region_of(area_of("PROPERTIES"), "NAVIGATION_BAR"))
record(generic, "region")

# The 3D View.
area = area_of("VIEW_3D")
v3d, region = area.spaces[0].as_pointer(), region_of(area, "WINDOW")
rv3d = d.get("ARegion", region, "regiondata")
shading = v3d + d.members["View3D"]["shading"][0]
local = ctypes.create_string_buffer(8192)
runtime_flag = d.members["View3D"]["runtime"][0] + d.members["View3D_Runtime"]["flag"][0]


def view(**s):
    d.set("View3D", v3d, "flag", s.get("flag", 0))
    d.set("View3D", v3d, "flag2", s.get("flag2", 0))
    d.set("RegionView3D", rv3d, "persp", s.get("persp", 1))
    for k in ("type", "flag", "background_type", "use_compositor"):
        d.set("View3DShading", shading, k, s.get("shading_" + k, 3 if k == "type" else 0))
    c_int.from_address(ctypes.addressof(local) + runtime_flag).value = LOCAL_MAYBE_EMPTY if s.get("local") == 2 else 0
    d.set("View3D", v3d, "localvd", ctypes.addressof(local) if s.get("local") else 0)


def listener3d(name, region_kind):
    return Listener(static("space_view3d.cc", "", name), area, region_of(area, region_kind) if region_kind else None)


main = listener3d("view3d_main_region_listener", "WINDOW")
camera = d.get("View3D", v3d, "camera")
settings = [{}, {"persp": 2}, {"flag": 1 << 4}, {"flag2": 1 << 3}, {"local": 1}, {"local": 2}]
settings += [{"shading_type": t, "shading_use_compositor": u, "persp": p} for t in (2, 3, 4, 5, 6) for u in (1, 2) for p in (1, 2)]
for s in settings:
    view(**s)
    record(main, "view3d_main", **s)
view()
record(listener3d("view3d_header_region_listener", "HEADER"), "view3d_header")
record(listener3d("view3d_buttons_region_listener", "UI"), "view3d_buttons")
of_area = listener3d("space_view3d_listener", None)
for t in (3, 4, 5, 6):
    for f in (0, 1 << 7, 1 << 13):
        for s in ({}, {"flag2": 1 << 2}, {"shading_background_type": 1}):
            s = {"shading_type": t, "shading_flag": f, **s}
            view(**s)
            record(of_area, "view3d_area", **s)
view()
for name in ("region_listen", "header_region_listen"):
    f = i.function(f"ed::asset::shelf::{name}", None, P)
    record(Listener(f, area, region_of(area, "UI")), "asset_shelf_" + name)

# Notifiers about something: the scene, another one, the camera's data and another one's.
of_camera = scene.camera.data.as_pointer()
other_scene, other_camera = bpy.data.scenes.new("Other"), bpy.data.cameras.new("Other")
for persp in (1, 2):
    for with_camera in (0, 1):
        for category in (NC_SCENE, NC_CAMERA):
            for name, ref in (("scene", scene.as_pointer()), ("other scene", other_scene.as_pointer()),
                              ("camera", of_camera), ("other camera", other_camera.as_pointer())):
                view(persp=persp)
                d.set("View3D", v3d, "camera", camera if with_camera else 0)
                special.append(["render_viewport", persp, with_camera, category, name, main.call(category, 31, 0, 0, ref)])
# `BKE_screen_view3d_sync`: the view takes the scene's camera, and leaves the camera view when there is none.
for persp in (1, 2):
    for lock in (0, 1):
        for local_view in (0, 1):
            for scene_camera in (0, 1):
                view(persp=persp, local=local_view)
                d.set("View3D", v3d, "scenelock", lock)
                d.set("View3D", v3d, "camera", 0 if scene_camera else camera)
                old, scene.camera = scene.camera, scene.camera if scene_camera else None
                d.set("View3D", v3d, "camera", 0 if scene_camera else camera)
                code = main.call(NC_SCENE, 16, 0, 0, scene.as_pointer())
                has, now = d.get("View3D", v3d, "camera") != 0, d.get("RegionView3D", rv3d, "persp")
                scene.camera = old
                special.append(["sync", persp, lock, local_view, scene_camera, code, int(has), now])
view()
d.set("View3D", v3d, "camera", camera)

# Properties.
area = area_of("PROPERTIES")
sbuts = area.spaces[0].as_pointer()
of_area = Listener(static("space_buttons.cc", "", "buttons_area_listener"), area)
for tab in range(-1, 21):
    d.set("SpaceProperties", sbuts, "mainb", tab)
    record(of_area, "buttons_area", mainb=tab)
record(Listener(static("space_buttons.cc", "", "buttons_main_region_listener"), area, region_of(area, "WINDOW")), "buttons_main")

out = sys.argv[sys.argv.index("--") + 1]
result = {"data": DATA, "rows": rows, "configs": configs, "special": special}
with open(os.path.join(out, "listeners.json"), "w", encoding="utf-8", newline="\n") as f:
    json.dump(result, f, separators=(",", ":"))
    f.write("\n")
print("configs", len(configs), "rows", len(rows), "calls", len(configs) * 33 * len(DATA) * ACTIONS)
os._exit(0)
