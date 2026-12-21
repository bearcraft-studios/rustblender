# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""Fixtures for stepping through the Properties editor's tabs (`screen.space_context_cycle`,
editors/screen/screen_ops.cc), written by Blender.

blender.exe -b --factory-startup --python tools/space_context_cycle_reference.py -- OUT.json

For each file: opens it with its interface, lays its window out at 1920x1080 (as
tools/dump_screens.py does; no window is opened) and steps the first Properties editor's tab
forward and back with Blender's own operator, invoked as the key map's ctrl Tab and ctrl shift Tab
invoke it. Background mode never draws, and drawing is where the editor works out which tabs it
has (`buttons_context_compute`), so that runs before each step through Blender's own function.
After each step: the tab shown (`SpaceProperties.context`).
"""

import ctypes
import json
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_internals import Dna  # noqa: E402
from dump_screens import Blender  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
P = ctypes.c_void_p
# bke::WindowRuntime's eventstate, as tools/outliner_select_reference.py finds it.
WR_EVENTSTATE = 152
EV_TYPE, EV_VAL, EV_XY = 16, 18, 20
EVT_TABKEY, KM_PRESS = 0x00DB, 1

FILES = ["assets/startup.blend", "tests/data/v503_scene.blend", "tests/data/v503_depsgraph.blend"]
STEPS = ["NEXT"] * 17 + ["PREV"] * 5 + ["NEXT"] * 2 + ["PREV"] * 14


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    b = Blender()
    d = Dna("wmWindow")
    compute = b.i.function("buttons_context_compute", None, P, P)
    event = ctypes.create_string_buffer(256)
    files = []
    for path in FILES:
        b.load(os.path.join(HERE, "..", path))
        b.resize(1920, 1080, 1.0)
        b.refresh()
        win = bpy.context.window_manager.windows[0]
        area = next((a for a in win.screen.areas if a.type == "PROPERTIES"), None)
        if area is None:
            print("no Properties editor in", path)
            continue
        region = next(r for r in area.regions if r.type == "WINDOW")
        space = area.spaces[0]
        # Background mode gives windows no event state; invoking needs one.
        eventstate = ctypes.c_uint64.from_address(d.get("wmWindow", b.win, "runtime") + WR_EVENTSTATE)
        if eventstate.value != 0:
            raise SystemExit("the window has an event state already: WR_EVENTSTATE may be wrong")
        eventstate.value = ctypes.addressof(event)
        at = ctypes.addressof(event)
        ctypes.c_int16.from_address(at + EV_TYPE).value = EVT_TABKEY
        ctypes.c_int16.from_address(at + EV_VAL).value = KM_PRESS
        ctypes.c_int.from_address(at + EV_XY).value = area.x + area.width // 2
        ctypes.c_int.from_address(at + EV_XY + 4).value = area.y + area.height // 2
        steps = []
        try:
            with bpy.context.temp_override(window=win, area=area, region=region):
                compute(b.c, space.as_pointer())
                first = space.context
                for direction in STEPS:
                    compute(b.c, space.as_pointer())
                    ret = sorted(bpy.ops.screen.space_context_cycle("INVOKE_DEFAULT", direction=direction))
                    steps.append({"direction": direction, "ret": ret, "context": space.context})
        finally:
            eventstate.value = 0
        files.append({"file": path, "first": first, "steps": steps})
    with open(args[0], "w", encoding="utf-8", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "window": [1920, 1080, 1.0], "files": files}, f, indent=0)
        f.write("\n")


main()
