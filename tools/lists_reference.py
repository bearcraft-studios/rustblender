# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later
"""Fixtures for lists (interface/templates/interface_template_list.cc and what events do to them in
interface/interface_handlers.cc), written by Blender.

blender.exe -b --factory-startup --python tools/lists_reference.py -- OUT_DIR

Uses tests/data/v503_lists.blend (tools/make_list_file.py) and writes lists.json. The Properties editor is drawn
into memory and the events go to Blender's own handlers, as in drag_toggle_reference.py: the wheel with and
without ctrl and shift, the arrow keys, presses on rows, drags of the scroll bar and of the grip, the filter's
switches, and letters typed into the search and into names. After every event there is what the list keeps, the
active group, the groups' names and the list's buttons with their places; 0 when nothing changed.
"""

import ctypes
import json
import os
import random
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from drag_toggle_reference import EV, KM_NOTHING, KM_PRESS, KM_RELEASE, LEFTMOUSE, MOUSEMOVE, Drags  # noqa: E402

FILE = "tests/data/v503_lists.blend"
KM_DBL_CLICK = 4
WHEELUP, WHEELDOWN, ESC, RET, BACKSPACE, LEFT, RIGHT, UP, DOWN, HOME, END, DEL = 10, 11, 218, 220, 223, 137, 139, 140, 138, 167, 170, 224
# ButtonType.
TEXT, TOGGLE, SCROLL, LISTBOX, LISTROW, GRIP = 3, 9, 19, 30, 31, 47


class Lists(Drags):
    text = ""
    # These ask the system's window, which there is none of: they return at once.
    silent = ("WM_window_IME_begin", "WM_window_IME_end", "WM_cursor_modal_set", "WM_cursor_modal_restore")

    def __init__(self):
        super().__init__()
        for name in self.silent:
            at, old = self.i.address[name], ctypes.c_uint32()
            ctypes.windll.kernel32.VirtualProtect(ctypes.c_void_p(at), ctypes.c_size_t(1), 0x40, ctypes.byref(old))
            ctypes.c_uint8.from_address(at).value = 0xC3

    def put(self, buffer, field, *values):
        super().put(buffer, field, *values)
        if field == "type":
            ctypes.memmove(ctypes.addressof(buffer) + 36, self.text.encode()[:5].ljust(6, b"\0"), 6)

    def list_buttons(self):
        """[[kind, text, on, [xmin, xmax, ymin, ymax] in the window]] of the block with the list, in its order."""
        b, out = self.buttons, []
        for block in self.walk(self.d.get("ARegion", self.r, "runtime") + b.blocks):
            if b.text(block + b.name) != "DATA_PT_vertex_groups":
                continue
            start, end = (ctypes.c_uint64 * 2).from_address(block + b.list)
            for but in (ctypes.c_uint64 * ((end - start) // 8)).from_address(start):
                kind = ctypes.c_int8.from_address(but + b.kind).value
                if kind not in (TEXT, TOGGLE, SCROLL, LISTBOX, LISTROW, GRIP):
                    continue
                r = (ctypes.c_float * 4).from_address(but + b.rect)[:]
                x, y = (ctypes.c_float * 2)(r[0], r[1]), (ctypes.c_float * 2)(r[2], r[3])
                for n in (0, 1):
                    self.to_window(self.r, block, ctypes.addressof(x) + 4 * n, ctypes.addressof(y) + 4 * n)
                on = ctypes.c_int64.from_address(but + b.flag).value & 1
                text = b.text(but + b.drawn) if kind == TEXT else ""
                out.append([kind, text, on, [int(round(v)) for v in (*x, *y)]])
        return out

    def record(self):
        region = next(r for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "PROPERTIES" for r in a.regions if r.type == "WINDOW")
        d, at = self.dl, region.as_pointer()
        first = d.members["ARegion"]["ui_lists"][0]
        group = bpy.data.objects["Cube"].vertex_groups
        kept = []
        for l in self.walk(at + first):
            text = lambda name: ctypes.string_at(l + d.members["uiList"][name][0]).decode()
            if text("list_id").startswith("MESH_UL_vgroups"):
                names = ("list_scroll", "list_grip", "list_last_len", "list_last_activei", "filter_flag", "filter_sort_flag")
                kept = [d.get("uiList", l, n) for n in names] + [text("filter_byname")]
        buttons = [[k, t, on, r] for k, t, on, r in self.list_buttons()]
        return [kept, group.active_index, [g.name for g in group], buttons]


def run(b, rng, count):
    b.show()
    now, out = [b.record()], []
    of = lambda kind: [s for s in b.list_buttons() if s[0] == kind]
    middle = lambda r: [(r[0] + r[1]) // 2, (r[2] + r[3]) // 2]
    keys = {" ": 32, ".": 46}
    for n in range(count):
        events = []
        after = []

        def step(kind, val, xy, mods="", text=""):
            b.text = text
            b.event_and_draw(kind, val, xy, mods)
            b.text = ""
            now.append(b.record())
            events.append([kind, val, xy, mods, text])
            after.append(now[-1] if now[-1] != now[-2] else 0)

        def press(xy, mods="", double=False):
            step(MOUSEMOVE, KM_NOTHING, xy)
            step(LEFTMOUSE, KM_PRESS, xy, mods)
            step(LEFTMOUSE, KM_RELEASE, xy, mods)
            if double:
                step(LEFTMOUSE, KM_DBL_CLICK, xy)
                step(LEFTMOUSE, KM_RELEASE, xy)

        def write(xy, texts):
            for t in texts:
                key = {"<": BACKSPACE, ">": RET, "!": ESC, "{": LEFT, "}": RIGHT, "^": HOME, "$": END, "~": DEL}.get(t)
                step(key or keys.get(t, ord(t.lower())), KM_PRESS, xy, "", "" if key else t)

        box, rows = of(LISTBOX)[0][3], of(LISTROW)
        scroll, grip = of(SCROLL), of(GRIP)[0][3]
        search = [s for s in of(TEXT) if s[3][3] < grip[2]]
        switches = [s for s in of(TOGGLE) if s[3][3] <= grip[3]]
        ways = ["wheel", "ctrl", "ctrl", "shift", "arrow", "row", "row", "bar", "grip", "switch", "switch", "rename"]
        ways += ["search", "search", "search"] if search else ["show"]
        way = rng.choice(ways)
        inside = [rng.randint(box[0] + 5, box[1] - 5), rng.randint(box[2] + 5, box[3] - 5)]
        if way == "wheel":
            if not scroll:
                continue
            step(MOUSEMOVE, KM_NOTHING, inside)
            kind = rng.choice([WHEELUP, WHEELDOWN, WHEELDOWN])
            for _ in range(rng.randint(1, 6)):
                step(kind, KM_PRESS, inside)
        elif way in ("ctrl", "shift", "arrow"):
            step(MOUSEMOVE, KM_NOTHING, inside)
            kind = rng.choice([UP, DOWN, LEFT, RIGHT] if way == "arrow" else [WHEELUP, WHEELDOWN])
            for _ in range(rng.randint(1, 5)):
                step(kind, KM_PRESS, inside, "" if way == "arrow" else way)
        elif way == "row":
            if not rows:
                continue
            press([rng.randint(box[0] + 12, box[1] - 60), middle(rng.choice(rows)[3])[1]])
        elif way in ("bar", "grip"):
            if way == "bar" and not scroll:
                continue
            x, y = middle(scroll[0][3] if way == "bar" else grip)
            step(MOUSEMOVE, KM_NOTHING, [x, y])
            step(LEFTMOUSE, KM_PRESS, [x, y])
            for _ in range(rng.randint(1, 5)):
                x, y = x + rng.randint(-20, 20), max(y + rng.randint(-60, 60), 5)
                step(MOUSEMOVE, KM_NOTHING, [x, y])
            if rng.random() < 0.2:
                step(ESC, KM_PRESS, [x, y])
            step(LEFTMOUSE, KM_RELEASE, [x, y])
        elif way in ("switch", "show"):
            press(middle((rng.choice(switches) if way == "switch" else min(switches, key=lambda s: s[3][0]))[3]))
        elif way == "search":
            at = middle(search[0][3])
            press(at)
            write(at, rng.choice(["<", "a", "leg", ".l", "e<h", "f[o]", "?a", "x", "ar!", "am{r", "*.R", "head^~", "oo<<"]) + ">")
        elif way == "rename":
            texts = [t for t in of(TEXT) if t[3][2] > grip[3]]
            if not texts:
                continue
            at = middle(rng.choice(texts)[3])
            press(at, *(("ctrl",) if rng.random() < 0.5 else ("", True)))
            write(at, rng.choice(["Bone>", "head>", "$x>", "^my>", "no!", "}.001>", "a b>"]))
        step(MOUSEMOVE, KM_NOTHING, [5, 5])
        out.append({"way": way, "events": events, "after": after})
    return {"first": now[0], "steps": out}


def main():
    from blender_internals import Dna

    out = sys.argv[sys.argv.index("--") + 1]
    b = Lists()
    b.dl = Dna("ARegion", "uiList")
    b.open(os.path.join(HERE, "..", FILE), "DATA")
    b.at(4, 0)
    done = run(b, random.Random(11), 170)
    b.close()
    with open(os.path.join(out, "lists.json"), "w", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "file": FILE, **done}, f, separators=(",", ":"))
        f.write("\n")


if __name__ == "__main__":
    main()
