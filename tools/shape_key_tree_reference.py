# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later
"""Fixtures for the tree of shape keys (interface/views/tree_view.cc, the `UI_OT_view_*` operators of
interface/interface_ops.cc and object/interface_template_shape_key_tree.cc), written by Blender.

blender.exe -b --factory-startup --enable-event-simulate --python tools/shape_key_tree_reference.py -- OUT_DIR

Uses tests/data/v503_shape_keys_{few,many}.blend and writes shape_key_tree.json. The Properties editor is drawn into
memory as in drag_toggle_reference.py, but events go through all of the window manager (`wm_event_do_handlers`), for the
key map's operators and for what is dragged and dropped: presses with and without ctrl and shift, double clicks, F2, X,
the arrow keys, pages, the wheel, drags of rows, of the scroll bar and of the grip, the switches of the search's row, and
letters typed into the search and into names. After every event there is what the region keeps of the view, the active
key, the keys (name, selected, relative to, place) and the view's buttons with their places; 0 when nothing changed.
"""

import ctypes
import json
import os
import random
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from drag_toggle_reference import KM_NOTHING, KM_PRESS, KM_RELEASE, LEFTMOUSE, MOUSEMOVE  # noqa: E402
from lists_reference import KM_DBL_CLICK, Lists  # noqa: E402

TEXT, TOGGLE, ICONTOGGLEN, SCROLL, LABEL, GRIP, VIEWITEM = 3, 9, 12, 19, 21, 47, 49
KINDS = (TEXT, TOGGLE, ICONTOGGLEN, SCROLL, LABEL, GRIP, VIEWITEM)
KEYS = {"<": "BACK_SPACE", ">": "RET", "!": "ESC", "{": "LEFT_ARROW", "}": "RIGHT_ARROW", "^": "HOME", "$": "END", "~": "DEL",
        ".": "PERIOD", " ": "SPACE", "*": "NUMPAD_ASTERIX", "1": "ONE", "2": "TWO"}


class Trees(Lists):
    silent = (*Lists.silent, "WM_window_IME_region_refresh")

    def __init__(self):
        super().__init__()
        self.handle_all = self.i.function("wm_event_do_handlers", None, ctypes.c_void_p)
        # The window under the pointer is the only one there is: `mov rax, rcx; ret`. The arrow keys don't move the
        # pointer: `xor eax, eax; ret`.
        for name, code in (("WM_window_find_under_cursor", b"\x48\x89\xc8\xc3"), ("wm_cursor_arrow_move", b"\x31\xc0\xc3")):
            at, old = self.i.address[name], ctypes.c_uint32()
            ctypes.windll.kernel32.VirtualProtect(ctypes.c_void_p(at), ctypes.c_size_t(4), 0x40, ctypes.byref(old))
            ctypes.memmove(at, code, len(code))

    def send(self, kind, val, xy, mods=""):
        """`kind` by its name in RNA; `val` KM_DBL_CLICK for the second press."""
        window = bpy.context.window_manager.windows[0]
        value = {KM_NOTHING: "NOTHING", KM_RELEASE: "RELEASE"}.get(val, "PRESS")
        held = {"shift": "shift" in mods, "ctrl": "ctrl" in mods}
        event = window.event_simulate(kind, value, unicode=self.text or None, x=xy[0], y=xy[1], **held)
        if val == KM_DBL_CLICK:
            ctypes.c_int16.from_address(event.as_pointer() + 18).value = KM_DBL_CLICK
        self.handle()

    def open(self, path, context=None):
        super().open(path, context)
        # Without a window Blender doesn't load its key configuration: load it as the start does.
        bpy.utils.keyconfig_set(bpy.utils.preset_find("Blender", "keyconfig"))
        self.i.function("WM_keyconfig_update_postpone_end", None)()
        bpy.context.window_manager.keyconfigs.update()

    def handle(self):
        self.handle_all(self.c)
        self.ctx_window(self.c, self.win)
        bpy.context.view_layer.update()

    def event_and_draw(self, kind, val, xy, mods=""):
        self.send(kind, val, xy, mods)
        self.show()
        # The move in place that some events ask for (`WM_event_add_mousemove`).
        self.handle()
        self.show()

    def list_buttons(self):
        b, out = self.buttons, []
        for block in self.walk(self.d.get("ARegion", self.r, "runtime") + b.blocks):
            if b.text(block + b.name) != "DATA_PT_shape_keys":
                continue
            start, end = (ctypes.c_uint64 * 2).from_address(block + b.list)
            for but in (ctypes.c_uint64 * ((end - start) // 8)).from_address(start):
                kind = ctypes.c_int8.from_address(but + b.kind).value
                text = b.text(but + b.drawn) if kind in (TEXT, LABEL) else ""
                if kind not in KINDS or (kind == LABEL and not text):
                    continue
                r = (ctypes.c_float * 4).from_address(but + b.rect)[:]
                x, y = (ctypes.c_float * 2)(r[0], r[1]), (ctypes.c_float * 2)(r[2], r[3])
                for n in (0, 1):
                    self.to_window(self.r, block, ctypes.addressof(x) + 4 * n, ctypes.addressof(y) + 4 * n)
                on = ctypes.c_int64.from_address(but + b.flag).value & 1
                out.append([kind, text, on, [int(round(v)) for v in (*x, *y)]])
        return out

    def record(self):
        region = next(r for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "PROPERTIES" for r in a.regions if r.type == "WINDOW")
        kept = []
        for link in self.walk(region.as_pointer() + self.dl.members["ARegion"]["view_states"][0]):
            state = link + self.dl.members["uiViewStateLink"]["state"][0]
            height, scroll = (ctypes.c_int32 * 2).from_address(state)
            flag, order = ctypes.c_uint16.from_address(state + 8).value, ctypes.c_uint8.from_address(state + 15).value
            kept.append([ctypes.string_at(link + 16).decode(), height, scroll, flag, order, ctypes.string_at(state + 16).decode()])
        ob = bpy.context.object
        blocks = ob.data.shape_keys.key_blocks if ob.data.shape_keys else []
        flag = self.dl.members["KeyBlock"]["flag"][0]
        chosen = lambda k: ctypes.c_int16.from_address(k.as_pointer() + flag).value >> 1 & 1
        keys = [[k.name, chosen(k), k.relative_key.name, round(k.frame, 3)] for k in blocks]
        return [kept, ob.active_shape_key_index if blocks else -1, keys, self.list_buttons()]


def run(b, rng, count):
    b.show()
    now, out = [b.record()], []
    of = lambda kind: [s for s in b.list_buttons() if s[0] == kind]
    middle = lambda r: [(r[0] + r[1]) // 2, (r[2] + r[3]) // 2]
    for _ in range(count):
        events, after = [], []

        def step(kind, val, xy, mods="", text=""):
            b.text = text
            b.event_and_draw(kind, val, xy, mods)
            b.text = ""
            now.append(b.record())
            events.append([kind, val, xy, mods, text])
            after.append(now[-1] if now[-1] != now[-2] else 0)

        def move(xy):
            step("MOUSEMOVE", KM_NOTHING, xy)

        def press(xy, mods="", double=False):
            move(xy)
            step("LEFTMOUSE", KM_PRESS, xy, mods)
            step("LEFTMOUSE", KM_RELEASE, xy, mods)
            if double:
                step("LEFTMOUSE", KM_DBL_CLICK, xy)
                step("LEFTMOUSE", KM_RELEASE, xy)

        def key(name, xy, text=""):
            step(name, KM_PRESS, xy, "", text)
            step(name, KM_RELEASE, xy)

        def write(xy, texts):
            for t in texts:
                key(KEYS.get(t, t.upper()), xy, "" if t in "<>!{}^$~" else t)

        named = [s for s in of(LABEL) if s[3][2] > of(GRIP)[0][3][3]]
        rows, scroll, grip = of(VIEWITEM), of(SCROLL), of(GRIP)[0][3]
        box = [rows[0][3][0], rows[0][3][1], min(r[3][2] for r in rows), max(r[3][3] for r in rows)]
        search = [s for s in of(TEXT) if s[3][3] < grip[2]]
        ways = ["row"] * 4 + ["range"] * 3 + ["extend"] * 3 + ["wheel", "arrows", "arrows", "page", "focus", "F2", "double", "bar", "grip", "switch"]
        ways += ["search"] * 3 if search else ["show"]
        ways += ["drag"] * 5 + (["delete"] if len(now[-1][2]) > 4 and rng.random() < 0.4 else [])
        way = rng.choice(ways)
        # Over the names, where nothing else is.
        row = lambda: [rng.randint(box[0] + 12, box[0] + 60), middle(rng.choice(named or rows)[3])[1]]
        if way in ("row", "range", "extend"):
            press(row(), {"range": "shift", "extend": "ctrl"}.get(way, ""))
        elif way == "wheel":
            at = row()
            move(at)
            name = rng.choice(["WHEELUPMOUSE", "WHEELDOWNMOUSE", "WHEELDOWNMOUSE"])
            for _ in range(rng.randint(1, 5)):
                step(name, KM_PRESS, at)
        elif way in ("arrows", "page", "focus", "delete"):
            at = row()
            move(at)
            names = {"arrows": ["UP_ARROW", "DOWN_ARROW"], "page": ["PAGE_UP", "PAGE_DOWN", "HOME", "END"],
                     "focus": ["NUMPAD_PERIOD"], "delete": ["X", "DEL"]}[way]
            for _ in range(1 if way in ("focus", "delete") else rng.randint(1, 4)):
                key(rng.choice(names), at)
        elif way in ("F2", "double"):
            at = row()
            if way == "double":
                press(at, "", True)
            else:
                move(at)
                key("F2", at)
            write(at, rng.choice(["Smile>", "brow>", "$x>", "^my>", "no!", "}.1>", "a b>", "Basis>"]))
        elif way in ("bar", "grip"):
            if way == "bar" and not scroll:
                continue
            x, y = middle(scroll[0][3] if way == "bar" else grip)
            move([x, y])
            step("LEFTMOUSE", KM_PRESS, [x, y])
            for _ in range(rng.randint(1, 5)):
                x, y = x + rng.randint(-20, 20), max(y + rng.randint(-60, 60), 5)
                move([x, y])
            if rng.random() < 0.2:
                key("ESC", [x, y])
            step("LEFTMOUSE", KM_RELEASE, [x, y])
        elif way in ("switch", "show"):
            all_there = [s for s in of(TOGGLE) + of(ICONTOGGLEN) if s[3][3] <= grip[3]]
            shown = [s for s in all_there if s[0] == ICONTOGGLEN]
            press(middle(rng.choice(shown if way == "show" or rng.random() < 0.2 else all_there)[3]))
        elif way == "search":
            at = middle(search[0][3])
            press(at)
            write(at, rng.choice(["<", "<", "a", "e<h", "x", "ar!", "am{r", "*R", "s^~", "oo<<", "i"]) + ">")
            if rng.random() < 0.5:
                key("RET", row() if rng.random() < 0.5 else [box[0] + 5, box[2] - 40])
        elif way == "drag":
            at = row()
            move(at)
            step("LEFTMOUSE", KM_PRESS, at, rng.choice(["", "", "ctrl"]))
            for _ in range(rng.randint(1, 3)):
                at = [rng.randint(box[0] + 12, box[1] - 30), rng.randint(box[2] - 25, box[3] + 25)]
                move(at)
            if rng.random() < 0.15:
                key("ESC", at)
            step("LEFTMOUSE", KM_RELEASE, at)
        move([5, 5])
        out.append({"way": way, "events": events, "after": after})
    return {"first": now[0], "steps": out}


def main():
    from blender_internals import Dna

    out = sys.argv[sys.argv.index("--") + 1]
    b, sets = Trees(), []
    b.dl = Dna("ARegion", "uiViewStateLink", "KeyBlock")
    for name in ("many", "few"):
        file = f"tests/data/v503_shape_keys_{name}.blend"
        b.open(os.path.join(HERE, "..", file), "DATA")
        b.at(4, 0)
        sets.append({"file": file, **run(b, random.Random(5), 130)})
        b.close()
    with open(os.path.join(out, "shape_key_tree.json"), "w", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "sets": sets}, f, separators=(",", ":"))
        f.write("\n")
    # Closing isn't made for a window that isn't there.
    sys.stdout.flush()
    os._exit(0)


if __name__ == "__main__":
    main()
