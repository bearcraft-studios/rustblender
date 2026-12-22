# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""Fixtures for dragging over buttons that are on or off (interface/interface_handlers.cc, "Button Drag
Toggle"), written by Blender.

blender.exe -b --factory-startup --python tools/drag_toggle_reference.py -- OUT_DIR

Writes v503_drag.blend (that of outliner_restrict_reference.py with the users' column shown) and
drag_toggle.json. Regions are drawn into memory as in draw_ui.py, so the buttons are Blender's own, and
the events go to Blender's own handlers: the window's modal ones in their order, then the region's
(`region_handler`). Each drag begins on a random button that is on or off and goes to random places: over
the buttons of the same row or column, beside them, on their edges, out of the region, or too short to be
a drag. After every event the region is drawn again and recorded: its buttons that are on or off in
reading order (kind, then + or -; 0 when nothing changed), and for the Outliner a number made of what outliner_restrict_reference.py
records after a click.
"""

import ctypes
import json
import os
import random
import subprocess
import sys
from ctypes import c_float, c_int, c_void_p as P

import bpy
import gpu

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from blender_internals import Dna  # noqa: E402
from draw_ui import Buttons, Drawn  # noqa: E402
from outliner_restrict_reference import make, state  # noqa: E402

LEFTMOUSE, MOUSEMOVE = 1, 4
KM_NOTHING, KM_PRESS, KM_RELEASE = 0, 1, 2
# wmEvent, as 64-bit MSVC lays it out.
EV = {"type": (16, "h"), "val": (18, "h"), "xy": (20, "i"), "mval": (28, "i"), "modifier": (42, "B"), "prev_type": (88, "h"),
      "prev_val": (90, "h"), "prev_xy": (92, "i"), "prev_press_type": (100, "h"), "prev_press_xy": (104, "i")}
# bke::WindowRuntime::modalhandlers; wmEventHandler_UI: flag, handle_fn, user_data, context.area, context.region.
WR_EVENTSTATE, WR_MODAL = 152, 96
H_FLAG, H_FN, H_USER, H_AREA, H_REGION = 20, 32, 48, 56, 64
BLOCKING, DO_FREE = 1, 128
HIDDEN, SCROLLED, DISABLED, SELECT = 1 << 4, 1 << 1, 1 << 14, 1
# Row, Toggle, ToggleN, IconToggle, IconToggleN, Checkbox, CheckboxN, Tab.
KINDS = {2, 9, 10, 11, 12, 14, 15, 17}


def number(state):
    """FNV-1a of the state's JSON."""
    h = 0x811C9DC5
    for c in json.dumps(state, sort_keys=True, separators=(",", ":")).encode():
        h = ((h ^ c) * 0x01000193) & 0xFFFFFFFF
    return h


class Drags(Drawn):
    def __init__(self):
        super().__init__()
        f = self.i.function
        self.region_handler = self.i.static_function("interface_handlers", "blender::ui::region_handler", c_int, P, P, P)
        self.threshold = f("WM_event_drag_threshold", c_int, P)
        self.to_window = f("ui::block_to_window_fl", None, P, P, P, P)
        self.redraw = f("ED_region_tag_redraw", None, P)
        self.runtime = 0
        self.ev = ctypes.create_string_buffer(4096)
        self.dd = Dna("LayerCollection", "Collection", "Object")

    def open(self, path, context=None):
        self.close()
        self.load(path)
        self.resize(1920, 1080, 1.0)
        if self.buttons is None:
            self.ui_init()
            self.style_init()
        self.prepare()
        self.refresh()
        if self.buttons is None:
            self.buttons = Buttons(self)
        self.runtime = self.d.get("wmWindow", self.win, "runtime")
        self.prev = (0, 0, [0, 0])
        self.press = (0, [0, 0])
        if context:
            space = next(a for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "PROPERTIES").spaces[0]
            space.context = context

    def close(self):
        """Takes back the event state, which belongs to Python, before Blender frees it."""
        if self.runtime:
            ctypes.c_uint64.from_address(self.runtime + WR_EVENTSTATE).value = 0
            self.runtime = 0

    def at(self, spacetype, regiontype):
        d = self.d
        self.a = next(a for a in self.screen_areas() if d.get("ScrArea", a, "spacetype") == spacetype)
        self.r = next(r for r in self.regions(self.a) if d.get("ARegion", r, "regiontype") == regiontype)

    def show(self):
        """Draws the region again, laid out anew."""
        d, a = self.d, self.a
        self.ctx_area(self.c, a)
        for r in self.regions(a):
            if d.get("ARegion", r, "flag") & 1 << 10:
                continue
            self.ctx_region(self.c, r)
            self.layout(self.c, r)
        self.update_sizes(self.wm, self.win, a)
        self.ctx_region(self.c, self.r)
        self.redraw(self.r)
        w, h = d.get("ARegion", self.r, "winx"), d.get("ARegion", self.r, "winy")
        target = gpu.types.GPUOffScreen(w, h, format="RGBA8")
        with target.bind():
            gpu.state.scissor_test_set(True)
            gpu.state.scissor_set(0, 0, w, h)
            self.draw(self.c, self.r)
            gpu.state.scissor_test_set(False)
        target.free()
        self.ctx_region(self.c, None)
        self.ctx_area(self.c, None)

    def put(self, buffer, field, *values):
        offset, kind = EV[field]
        of = {"h": ctypes.c_int16, "i": c_int, "B": ctypes.c_uint8}[kind]
        for n, v in enumerate(values):
            of.from_address(ctypes.addressof(buffer) + offset + n * ctypes.sizeof(of)).value = v

    def send(self, kind, val, xy, mods=""):
        """One event through the handlers, as `wm_event_do_handlers` gives it to the interface's."""
        d = self.d
        rect = d.get("ARegion", self.r, "winrct")
        modifier = (1 if "shift" in mods else 0) | (2 if "ctrl" in mods else 0)
        if val == KM_PRESS:
            self.press = (kind, list(xy))
        for b in (self.ev, self.event):
            for field, values in (("type", [kind]), ("val", [val]), ("xy", xy), ("mval", [xy[0] - rect[0], xy[1] - rect[2]]),
                                  ("modifier", [modifier]), ("prev_type", [self.prev[0]]), ("prev_val", [self.prev[1]]),
                                  ("prev_xy", self.prev[2]), ("prev_press_type", [self.press[0]]),
                                  ("prev_press_xy", self.press[1])):
                self.put(b, field, *values)
        self.prev = (kind, val, list(xy)) if kind != MOUSEMOVE else (*self.prev[:2], list(xy))
        event = ctypes.addressof(self.ev)
        prev_xy = ctypes.cast(event + EV["prev_xy"][0], ctypes.POINTER(c_int))[:2]
        if self.press[0] == LEFTMOUSE and self.threshold(event) != 3:
            raise SystemExit("EV_PREV_PRESS_TYPE may be wrong")
        read = lambda at: ctypes.c_uint64.from_address(at).value
        done = False
        for h in self.walk(self.runtime + WR_MODAL):
            flag = c_int.from_address(h + H_FLAG).value
            if flag & DO_FREE:
                continue
            self.ctx_area(self.c, read(h + H_AREA))
            self.ctx_region(self.c, read(h + H_REGION))
            handler = ctypes.CFUNCTYPE(c_int, P, P, P)(read(h + H_FN))
            if handler(self.c, event, read(h + H_USER)) or flag & BLOCKING:
                done = True
                break
        # A move also reaches the region it left.
        inside = lambda p: rect[0] <= p[0] <= rect[1] and rect[2] <= p[1] <= rect[3]
        if not done and (inside(xy) or (kind == MOUSEMOVE and inside(prev_xy))):
            self.ctx_area(self.c, self.a)
            self.ctx_region(self.c, self.r)
            self.region_handler(self.c, event, None)
        self.ctx_region(self.c, None)
        self.ctx_area(self.c, None)
        bpy.context.view_layer.update()

    def event_and_draw(self, kind, val, xy, mods=""):
        """An event, then the moves in place it asks for (`WM_event_add_mousemove`), each drawn."""
        self.send(kind, val, xy, mods)
        self.show()
        offset = self.d.members["wmWindow"]["addmousemove"][0]
        flag = ctypes.c_int8.from_address(self.win + offset)
        for _ in range(4):
            if not flag.value:
                break
            flag.value = 0
            self.send(MOUSEMOVE, KM_NOTHING, xy, mods)
            self.show()

    def switches(self):
        """[(kind, on, can be used, [xmin, xmax, ymin, ymax] in the window)] in reading order."""
        b, out = self.buttons, []
        for block in self.walk(self.d.get("ARegion", self.r, "runtime") + b.blocks):
            start, end = (ctypes.c_uint64 * 2).from_address(block + b.list)
            for but in (ctypes.c_uint64 * ((end - start) // 8)).from_address(start) if end > start else ():
                kind = ctypes.c_int8.from_address(but + b.kind).value
                flag = ctypes.c_int64.from_address(but + b.flag).value
                if kind not in KINDS or flag & (HIDDEN | SCROLLED):
                    continue
                r = (c_float * 4).from_address(but + b.rect)[:]
                x, y = (c_float * 2)(r[0], r[1]), (c_float * 2)(r[2], r[3])
                for n in (0, 1):
                    self.to_window(self.r, block, ctypes.addressof(x) + 4 * n, ctypes.addressof(y) + 4 * n)
                out.append((kind, flag & SELECT != 0, not flag & DISABLED, [int(round(v)) for v in (*x, *y)]))
        out.sort(key=lambda s: (-(s[3][2] + s[3][3]), s[3][0] + s[3][1]))
        return out

    def record(self):
        rect = self.d.get("ARegion", self.r, "winrct")
        # Those scrolled out of the region are left out: lists further down aren't in RustBlender yet.
        seen = [s for s in self.switches() if s[3][2] + s[3][3] >= 2 * rect[2]]
        text = "".join(f"{k}{'+' if on else '-'}" for k, on, _, _ in seen)
        if self.d.get("ScrArea", self.a, "spacetype") != 3:
            return [text]
        return [text, number(state(bpy.context.view_layer, self.dd))]


def run(b, rng, count, mods):
    """The drags: [{mods, events: [[x, y], ...], after: [...]}]: a move to the first place and a press there,
    moves to the others, and the release at the last."""
    d, out = b.d, []
    b.show()
    # How many use each collection and object, before and after.
    count_users = lambda: [[i.name, i.users] for all in (bpy.data.collections, bpy.data.objects) for i in all]
    users = [count_users()]
    first = b.record()
    now = [first]
    for _ in range(count):
        rect = d.get("ARegion", b.r, "winrct")
        inside = lambda s: rect[0] <= s[3][0] and s[3][1] <= rect[1] + 3 and rect[2] <= s[3][2] and s[3][3] <= rect[3]
        all_there = [s for s in b.switches() if s[2] and inside(s)]
        _, _, _, (x0, x1, y0, y1) = rng.choice(all_there)
        held = rng.choice(mods)
        places = [[rng.randint(x0 + 2, x1 - 4), rng.randint(y0 + 2, y1 - 2)]]
        way = rng.choice(["short", "column", "column", "row", "buttons", "edges", "region", "outside"])
        for n in range(rng.randint(1, 5)):
            x, y = places[-1]
            _, _, _, (a0, a1, b0, b1) = rng.choice(all_there)
            if way == "short":
                x, y = places[0][0] + rng.randint(-2, 2), places[0][1] + rng.randint(-2, 2)
            elif way == "column":
                _, _, _, (_, _, b0, b1) = rng.choice([s for s in all_there if s[3][0] == x0])
                x, y = places[0][0] + rng.randint(-25, 25), rng.randint(b0, b1)
            elif way == "row":
                _, _, _, (a0, a1, _, _) = rng.choice([s for s in all_there if s[3][2] == y0])
                x, y = rng.randint(a0, a1), places[0][1] + rng.randint(-12, 12)
            elif way == "buttons":
                x, y = rng.randint(a0, a1), rng.randint(b0, b1)
            elif way == "edges":
                x, y = rng.choice([a0, a1, places[0][0]]), rng.choice([b0, b1, b0 - 1, b1 + 1])
            elif way == "region":
                x, y = rng.randint(rect[0], rect[1]), rng.randint(rect[2], rect[3])
            else:
                x, y = rng.randint(rect[0] - 100, rect[1] + 100), rng.randint(rect[2] - 100, rect[3] + 100)
            places.append([min(max(x, 0), 1919), min(max(y, 0), 1079)])
        after = []

        def step(*event):
            b.event_and_draw(*event, held)
            now.append(b.record())
            after.append(now[-1] if now[-1] != now[-2] else 0)

        step(MOUSEMOVE, KM_NOTHING, places[0])
        step(LEFTMOUSE, KM_PRESS, places[0])
        for p in places[1:]:
            step(MOUSEMOVE, KM_NOTHING, p)
        step(LEFTMOUSE, KM_RELEASE, places[-1])
        out.append({"way": way, "mods": held, "places": places, "after": after})
        # Away from every button, for the next drag to begin anew.
        b.event_and_draw(MOUSEMOVE, KM_NOTHING, [rect[0] - 5, rect[2] - 5] if rect[0] > 5 and rect[2] > 5 else [1919, 1079])
    users.append(count_users())
    return {"first": first, "drags": out, "users": users}


# (file, the Properties editor's tab, editor, region, how many drags, modifiers)
SETS = [
    ("tests/data/v503_drag.blend", None, 3, 0, 130, ["", "", "", "", "ctrl", "shift", "ctrl shift"]),
    ("assets/startup.blend", None, 4, 9, 25, [""]),
    ("assets/startup.blend", "VIEW_LAYER", 4, 0, 40, [""]),
    ("assets/startup.blend", None, 1, 1, 40, [""]),
    ("assets/startup.blend", "OBJECT", 4, 0, 25, [""]),
]


def one(out, n):
    """One set, in a Blender of its own: what background mode leaves half done adds up over files."""
    file, context, space, region, count, mods = SETS[n]
    path = os.path.join(out, "v503_drag.blend") if "drag" in file else os.path.join(HERE, "..", file)
    b, value = Drags(), None
    b.open(path, context)
    b.at(space, region)
    if context:
        s = next(a for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "PROPERTIES").spaces[0]
        value = s.bl_rna.properties["context"].enum_items[context].value
    done = {"file": file, "context": value, "space": space, "region": region, **run(b, random.Random(7), count, mods)}
    b.close()
    with open(os.path.join(out, f"set{n}.json"), "w") as f:
        json.dump(done, f)


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    out = args[0]
    if len(args) > 1:
        return one(out, int(args[1]))
    make(os.path.join(out, "v503_drag.blend"), users=True)
    sets = []
    for n in range(len(SETS)):
        part = os.path.join(out, f"set{n}.json")
        subprocess.run([bpy.app.binary_path, "-b", "--factory-startup", "-noaudio", "--python-exit-code", "1", "--python",
                        os.path.abspath(__file__), "--", out, str(n)], stdout=subprocess.DEVNULL)
        with open(part) as f:
            sets.append(json.load(f))
        os.remove(part)
    with open(os.path.join(out, "drag_toggle.json"), "w", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "sets": sets}, f, separators=(",", ":"))
        f.write("\n")


if __name__ == "__main__":
    main()
