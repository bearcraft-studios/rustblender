# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Every kind of button in its states, drawn by Blender itself into memory: no window is opened.

Run inside a headless Blender 5.3.1 (Windows, with its blender.pdb):

    blender -b --factory-startup -noaudio --python-exit-code 1 --python tools/draw_widgets.py -- OUT_FOLDER

Writes `widgets-SCALE.png` and `widgets.json` with each button's kind, flags, text and place, from
which `crates/interface/tests/blender_widgets.rs` makes the same buttons and compares the pixels.
"""

import ctypes
import json
import os
import sys
from ctypes import c_char_p, c_float, c_int, c_int64, c_short, c_void_p as P

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw_ui import Buttons, Drawn, write_png  # noqa: E402

KINDS = ("But Row Text TextBox Menu ButMenu Num NumSlider Toggle ToggleN IconToggle IconToggleN ButToggle Checkbox "
         "CheckboxN Color Tab Popover Scroll Block Label KeyEvent HsvCube Pulldown Roundbox ColorBand Unitvec Curve "
         "CurveProfile ListBox ListRow HsvCircle TrackPreview SearchMenu Extra PreviewTile HotkeyEvent Image Histogram "
         "Waveform Vectorscope Progress NodeSocket Sepr SeprLine SeprSpacer Grip Decorator ViewItem").split()
EMBOSS = {"Emboss": 0, "None": 1, "Pulldown": 2, "PieMenu": 3, "NoneOrStatus": 4}
SELECT, HOVER, HAS_ICON, SELECT_DRAW, NO_MATCH = 1, 4, 8, 32, 64
ICON_SUBMENU, DISABLED, ANIMATED, ANIMATED_KEY, DRIVEN, REDALERT, INACTIVE = (1 << i for i in (8, 14, 15, 16, 17, 18, 19))
ACTIVE_DEFAULT, LIST_ITEM, HAS_SEP_CHAR, OVERRIDDEN = 1 << 23, 1 << 24, 1 << 27, 1 << 31
TEXT_LEFT, TEXT_RIGHT, BOX_ITEM = 1 << 1, 1 << 3, 1 << 20
TOP, LEFT, RIGHT, DOWN, STITCH_TOP, STITCH_LEFT = (1 << i for i in range(14, 20))
HOVER_LEFT, HOVER_RIGHT, CHANGED, INDETERMINATE = 1 << 21, 1 << 22, 1 << 24, 1 << 26
FLOAT = 4
TH_BACK = 10


def wanted():
    """Rows of (emboss, theme of a pop-up, [button, ...]); a button is (kind, text, icon, flag,
    drawflag, value, width)."""
    states = [0, HOVER, SELECT, SELECT | HOVER, DISABLED, INACTIVE, REDALERT, ANIMATED, ANIMATED_KEY, DRIVEN, OVERRIDDEN,
              ACTIVE_DEFAULT]
    rows = []
    for kind in ("But", "Toggle", "Row", "Tab", "Checkbox", "Num", "NumSlider", "Menu", "Pulldown", "Label", "ListRow"):
        value = 0.375 if kind.startswith("Num") else 0.0
        rows.append(("Emboss", 0, [(kind, "Name", "NONE", s, 0, value, 90) for s in states]))
    for kind in ("But", "Toggle", "Row", "Menu", "Label", "Checkbox", "Popover"):
        rows.append(("Emboss", 0, [(kind, "Cube", "OBJECT_DATA", s, 0, 0.0, 90) for s in states]))
        rows.append(("Emboss", 0, [(kind, "", "MESH_CUBE", s, 0, 0.0, 20) for s in states]))
    for emboss in ("None", "NoneOrStatus"):
        for kind in ("But", "Label", "Num", "Menu"):
            rows.append((emboss, 0, [(kind, "Name", "LIGHT", s, 0, 0.5, 90) for s in states]))
    for kind in ("But", "Menu", "Pulldown"):
        rows.append(("Pulldown", 1, [(kind, "Item", "FILE", s, 0, 0.0, 90) for s in states]))
        rows.append(("Pulldown", 1, [(kind, "Item|Ctrl A", "NONE", s | HAS_SEP_CHAR, 0, 0.0, 90) for s in states]))
    rows.append(("PieMenu", 0, [("But", "Pie", "CURSOR", s, 0, 0.0, 90) for s in states]))
    rows.append(("Emboss", 1, [("Label", "In a menu", "NONE", s, 0, 0.0, 90) for s in states]))
    rows.append(("Emboss", 1, [("Checkbox", "In a menu", "NONE", s, 0, 0.0, 90) for s in states]))
    joins = [TOP, DOWN, LEFT, RIGHT, DOWN | RIGHT, DOWN | LEFT, TOP | RIGHT, TOP | LEFT, TOP | DOWN, TOP | DOWN | LEFT,
             DOWN | STITCH_LEFT, TOP | STITCH_TOP]
    for kind in ("But", "Num", "NumSlider", "Menu"):
        value = 0.9 if kind.startswith("Num") else 0.0
        rows.append(("Emboss", 0, [(kind, "Join", "NONE", 0, j, value, 90) for j in joins]))
    rows.append(("Emboss", 0, [("NumSlider", "S", "NONE", 0, 0, v, 90) for v in (0.0, 0.01, 0.05, 0.1, 0.2, 0.5, 0.85, 0.95, 0.99, 1.0)]))
    rows.append(("Emboss", 0, [("Num", "Arrows", "NONE", HOVER, f, 0.5, 90) for f in (HOVER_LEFT, HOVER_RIGHT)]
                 + [(k, "Mixed", "NONE", s, INDETERMINATE, 0.5, 90) for k in ("Num", "NumSlider", "Checkbox") for s in (0, SELECT)]
                 + [(k, "Changed", "NONE", 0, CHANGED, 0.5, 90) for k in ("Num", "Toggle")]))
    rows.append(("Emboss", 0, [("Checkbox", "Right", "NONE", s, TEXT_RIGHT, 0.0, 90) for s in (0, SELECT, HOVER, DISABLED)]
                 + [("Label", "Right", "NONE", 0, TEXT_RIGHT, 0.0, 90), ("Label", "Boxed", "NONE", 0, BOX_ITEM, 0.0, 90)]
                 + [("But", "Left", "NONE", 0, TEXT_LEFT, 0.0, 90), ("Toggle", "List", "NONE", LIST_ITEM, 0, 0.0, 90)]
                 + [("Roundbox", "", "NONE", 0, 0, 0.0, 90), ("ListBox", "", "NONE", 0, 0, 0.0, 90)]))
    # Texts that are too long.
    rows.append(("Emboss", 0, [("Num", "A long name for", "NONE", 0, 0, 0.375, w) for w in (30, 50, 70, 90, 110, 130)]
                 + [("NumSlider", "Roughness", "NONE", 0, 0, 0.375, w) for w in (40, 60, 80, 100)]))
    rows.append(("Emboss", 0, [("But", "Something long to read", "NONE", 0, 0, 0.0, w) for w in (30, 50, 70, 90, 110, 130)]
                 + [("Menu", "Something long to read", "NONE", 0, 0, 0.0, w) for w in (40, 60, 80, 100)]))
    rows.append(("Pulldown", 1, [("But", "Something long|Shift Ctrl A", "NONE", HAS_SEP_CHAR, 0, 0.0, w) for w in (60, 90, 120, 150)]
                 + [("But", "Sub", "NONE", ICON_SUBMENU, 0, 0.0, 90), ("SeprLine", "", "NONE", 0, 0, 0.0, 90)]))
    for theme in (0, 1):
        rows.append(("Emboss", theme, [("But", n, i, s, 0, 0.0, 44) for n, i in (("A", "ADD"), ("", "SCENE_DATA"), ("B", "COLORSET_01_VEC"))
                                       for s in (0, HOVER, SELECT, DISABLED)]))
    return rows


class Widgets(Drawn):
    def __init__(self):
        super().__init__()
        f = self.i.function
        self.begin = f("ui::block_begin", P, P, P, P, c_int)
        self.block_draw = f("ui::block_draw", None, P, P)
        self.block_end = f("ui::block_end", None, P, P, ctypes.c_bool)
        self.theme_style = f("ui::block_theme_style_set", None, P, ctypes.c_char)
        self.icon_text = f("ui::uiDefIconTextBut", P, P, P, c_int, P, c_int, c_int, c_short, c_short, P, P)
        self.text = f("ui::uiDefBut", P, P, P, P, c_int, c_int, c_short, c_short, P, c_float, c_float, P)
        self.flag_on = f("ui::button_flag_enable", None, P, c_int64)
        self.draw_on = f("ui::button_drawflag_enable", None, P, c_int)
        self.theme_set = f("ui::theme::theme_set", None, c_int, c_int)
        self.clear = f("ui::theme::frame_buffer_clear", None, c_int)
        self.pixelspace = f("ED_region_pixelspace", None, P)
        self.keep = []
        self.drawstr_at = None

    def string(self, text):
        """A std::string by value is a pointer to one the callee may take over."""
        raw = text.encode()
        assert len(raw) < 16
        s = ctypes.create_string_buffer(32)
        ctypes.memmove(s, raw, len(raw))
        ctypes.c_uint64.from_buffer(s, 16).value = len(raw)
        ctypes.c_uint64.from_buffer(s, 24).value = 15
        self.keep.append(s)
        return ctypes.addressof(s)

    def ref(self, text):
        raw = ctypes.create_string_buffer(text.encode())
        r = (ctypes.c_uint64 * 3)(ctypes.addressof(raw), len(raw.value), 0)
        self.keep += [raw, r]
        return ctypes.addressof(r)

    def std_string(self, at):
        size, cap = (ctypes.c_uint64 * 2).from_address(at + 16)
        if size > cap or cap > 4096 or cap < 15:
            return None
        start = at if cap == 15 else ctypes.c_uint64.from_address(at).value
        return ctypes.string_at(start, size)

    def find_drawstr(self, button, text):
        """Where a button keeps the text it shows: the second of its strings that starts like this."""
        raw, found = text.encode(), []
        for at in range(16, 640, 8):
            s = self.std_string(button + at)
            if s is not None and s.startswith(raw):
                found.append(at)
        return found[1]

    def button(self, block, b, x, y, h):
        kind, text, icon, _, _, value, w = b
        v = c_float(value)
        self.keep.append(v)
        pointer = FLOAT if kind.startswith("Num") else 0
        of = ctypes.create_string_buffer(bytes([KINDS.index(kind) + 1, pointer, 0, 0]))
        self.keep.append(of)
        data = ctypes.addressof(v) if pointer else None
        none = self.ref("")
        if icon == "NONE":
            but = self.text(block, ctypes.addressof(of), self.ref(text), x, y, w, h, data, 0.0, 1.0, none)
        else:
            number = bpy.types.UILayout.bl_rna.functions["prop"].parameters["icon"].enum_items[icon].value
            but = self.icon_text(block, ctypes.addressof(of), number, self.ref(text), x, y, w, h, data, none)
        return but


def main():
    folder = sys.argv[sys.argv.index("--") + 1]
    os.makedirs(folder, exist_ok=True)
    b = Widgets()
    out = []
    for scale in (1.0, 1.25, 2.0):
        b.load(None)
        b.resize(int(3840 * scale), int(2600 * scale), scale)
        if scale == 1.0:
            b.ui_init()
        b.style_init()
        b.prepare()
        b.refresh()
        if b.buttons is None:
            b.buttons = Buttons(b)
        area = next(a for a, _ in b.areas() if b.d.get("ScrArea", a, "spacetype") == 1)
        region = [r for r in b.regions(area) if b.d.get("ARegion", r, "regiontype") == 0][0]
        w, h = int(1240 * scale), int(1640 * scale)
        x0, _, y0, _ = b.d.get("ARegion", region, "winrct")
        b.d.set("ARegion", region, "winrct", x0, x0 + w - 1, y0, y0 + h - 1)
        b.d.set("ARegion", region, "winx", w)
        b.d.set("ARegion", region, "winy", h)
        b.ctx_area(b.c, area)
        b.ctx_region(b.c, region)
        unit = int(18.0 * int(96.0 * scale * 0.75) / 72.0 + 0.5) + 2 * max(1, int(96.0 * scale * 0.75) // 64)
        spec = []

        def draw():
            # As in the Properties editor, where the backgrounds are solid.
            b.theme_set(4, 0)
            b.clear(TH_BACK)
            b.pixelspace(region)
            y = h - unit - int(4 * scale)
            for n, (emboss, theme, buttons) in enumerate(wanted()):
                block = b.begin(b.c, region, b.string("b%d" % n), EMBOSS[emboss])
                b.theme_style(block, bytes([theme]))
                x, made = int(6 * scale), []
                for button in buttons:
                    width = int(button[6] * scale)
                    made.append((b.button(block, button[:6] + (width,), x, y, unit), button, x, width))
                    x += width + int(8 * scale)
                b.block_end(b.c, block, False)
                for but, button, at, width in made:
                    # Only now: ending the block takes away what its data doesn't say.
                    b.flag_on(but, button[3])
                    b.draw_on(but, button[4])
                    if b.drawstr_at is None and button[1]:
                        b.drawstr_at = b.find_drawstr(but, button[1])
                    shown = b.std_string(but + b.drawstr_at).decode() if button[1] else ""
                    # What the button is in the end: ending the block presses some and moves tabs.
                    state = [c_int64.from_address(but + b.buttons.flag).value, c_int.from_address(but + b.buttons.drawflag).value]
                    x0, x1, y0, y1 = (c_float * 4).from_address(but + b.buttons.rect)
                    rect = [x0, y0, x1 - x0, y1 - y0]
                    spec.append([n, emboss, theme, *button[:3], *state, button[5], shown, *rect])
                b.block_draw(b.c, block)
                y -= unit + int(6 * scale)

        rgba = b.offscreen(w, h, draw)
        name = "widgets-%g.png" % scale
        write_png(os.path.join(folder, name), w, h, rgba)
        out.append({"picture": name, "scale": scale, "size": [w, h], "buttons": spec})
        print(name, w, h, len(spec), flush=True)
    with open(os.path.join(folder, "widgets.json"), "w", newline="\n") as f:
        json.dump(out, f)
    sys.stdout.flush()
    os._exit(0)


if __name__ == "__main__":
    main()
