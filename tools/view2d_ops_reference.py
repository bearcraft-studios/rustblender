# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later

"""Fixtures for the View2D operators (editors/interface/view2d/view2d_ops.cc), written by Blender.

blender.exe -b --factory-startup --python tools/view2d_ops_reference.py -- OUT.json

Opens assets/startup.blend, lays its window out at 1920x1080 (as tools/dump_screens.py does; no
window is opened), then for each case puts one region's View2D back as laid out, gives it a total
size when the case asks for one (`view2d_totRect_set`), and calls view2d.* operators on it one after
another through bpy (their exec, as a script or a redo calls them). After each call: what the
operator answered and every region's View2D of that area and the screen's timeline areas
(tot, cur, flag).
"""

import ctypes
import json
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dump_screens import Blender  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))

# (name, area type, region type, total size or None, [(operator, {properties})...])
TALL = [("scroll_down", {}), ("scroll_down", {}), ("scroll_down", {"page": True}),
        ("scroll_up", {"page": True}), ("scroll_up", {}), ("pan", {"deltax": 0, "deltay": -100}),
        ("pan", {"deltax": 30, "deltay": 5000}), ("scroll_right", {}), ("scroll_left", {}),
        ("zoom_in", {}), ("zoom_out", {}), ("zoom_out", {"zoomfacx": 0.1, "zoomfacy": 0.1}),
        ("zoom", {"deltax": 20.0, "deltay": 20.0}), ("reset", {}), ("scroll_down", {})]
CASES = [
    ("properties tall", "PROPERTIES", "WINDOW", (300, 3000), TALL),
    ("properties short", "PROPERTIES", "WINDOW", (300, 200), [("scroll_down", {}), ("scroll_up", {}),
                                                              ("scroll_down", {"page": True}), ("reset", {})]),
    ("properties as laid out", "PROPERTIES", "WINDOW", None, [("scroll_down", {}), ("scroll_up", {})]),
    ("properties tabs", "PROPERTIES", "NAVIGATION_BAR", (40, 2000), [("scroll_down", {}), ("scroll_down", {}),
                                                                     ("scroll_up", {}), ("reset", {})]),
    ("outliner", "OUTLINER", "WINDOW", (400, 2500), [("scroll_down", {}), ("scroll_down", {"page": True}),
                                                    ("zoom_in", {}), ("pan", {"deltax": -40, "deltay": 60}),
                                                    ("scroll_right", {}), ("reset", {})]),
    ("timeline", "DOPESHEET_EDITOR", "WINDOW", None, [("zoom_in", {}), ("zoom_out", {"zoomfacx": 0.2}),
                                                      ("scroll_right", {}), ("scroll_left", {}),
                                                      ("pan", {"deltax": 50, "deltay": 7}),
                                                      ("zoom", {"deltax": -30.0, "deltay": 0.0}),
                                                      ("scroll_down", {}), ("reset", {})]),
    ("3d view header", "VIEW_3D", "HEADER", (2600, 26), [("scroll_down", {}), ("scroll_right", {}),
                                                         ("scroll_right", {}), ("pan", {"deltax": -15}),
                                                         ("zoom_in", {}), ("reset", {})]),
]


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    b = Blender()
    b.load(os.path.join(HERE, "..", "assets", "startup.blend"))
    b.resize(1920, 1080, 1.0)
    b.refresh()
    tot_set = b.i.function("ui::view2d_totRect_set", None, ctypes.c_void_p, ctypes.c_int, ctypes.c_int)
    d, v2d_at = b.d, b.d.members["ARegion"]["v2d"][0]
    size = 152  # sizeof(View2D)
    win = bpy.context.window_manager.windows[0]

    def view(region):
        v = region.as_pointer() + v2d_at
        return [list(round(x, 4) for x in d.get("View2D", v, "tot")), list(round(x, 4) for x in d.get("View2D", v, "cur")),
                d.get("View2D", v, "flag")]

    cases = []
    for name, area_type, region_type, tot, ops in CASES:
        area = next(a for a in win.screen.areas if a.type == area_type)
        region = next(r for r in area.regions if r.type == region_type)
        watched = [r for r in area.regions] + [r for a in win.screen.areas if a.type == "DOPESHEET_EDITOR" and a != area
                                                for r in a.regions]
        saved = {r.as_pointer(): ctypes.string_at(r.as_pointer() + v2d_at, size) for r in watched}
        if tot:
            tot_set(region.as_pointer() + v2d_at, tot[0], tot[1])
        steps = [{"views": [view(r) for r in watched]}]
        for op, props in ops:
            with bpy.context.temp_override(window=win, area=area, region=region):
                try:
                    ret = sorted(getattr(bpy.ops.view2d, op)(**props))
                except RuntimeError as e:
                    ret = ["poll" if "poll" in str(e) else str(e)]
            steps.append({"op": op, "props": props, "ret": ret, "views": [view(r) for r in watched]})
        cases.append({"name": name, "area": area_type, "region": region_type, "tot": tot,
                      "regions": [r.type for r in watched], "steps": steps})
        for r in watched:
            ctypes.memmove(r.as_pointer() + v2d_at, saved[r.as_pointer()], size)
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "window": [1920, 1080, 1.0], "cases": cases}, f, indent=0)
        f.write("\n")


main()
