# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Pictures of Blender's own interface, drawn by itself into memory: no window is opened.

Run inside a headless Blender 5.3.1 (Windows, with its blender.pdb):

    blender -b --factory-startup -noaudio --python-exit-code 1 --python tools/draw_ui.py -- \
        OUT_FOLDER [--size WxH] [--scale S] [--workspace NAME] [--buttons] [FILE.blend]

Every visible region but 3D views' main ones becomes `N-editor-region.png`, and `regions.json` has
their places; with `--buttons`, `buttons.json` has every button: its kind, text, icon, flags and
rectangle. The functions that lay out and draw regions are called as the window manager would
(`wm_draw_area_offscreen`), see tools/blender_internals.py.
"""

import ctypes
import json
import os
import struct
import sys
import zlib
from ctypes import c_void_p as P

import bpy
import gpu

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dump_screens import Blender  # noqa: E402


def write_png(path, w, h, rgba):
    """`rgba`: rows from the bottom up, as the GPU gives them."""
    rows = b"".join(b"\0" + rgba[y * w * 4:(y + 1) * w * 4] for y in range(h - 1, -1, -1))

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(rows, 6)) + chunk(b"IEND", b""))


class Drawn(Blender):
    def __init__(self):
        super().__init__()
        f = self.i.function
        gpu.init()
        self.ui_init = f("ui::init", None)
        self.style_init = f("ui::style_init", None)
        self.ctx_region = f("CTX_wm_region_set", None, P, P)
        self.layout = f("ED_region_do_layout", None, P, P)
        self.update_sizes = f("ED_area_update_region_sizes", None, P, P, P)
        self.draw = f("ED_region_do_draw", None, P, P)
        self.event = ctypes.create_string_buffer(4096)
        self.buttons = None

    def prepare(self):
        """What a window has and a background Blender has not: the last event."""
        runtime = self.d.get("wmWindow", self.win, "runtime")
        at = ctypes.c_uint64.from_address(runtime + 152)
        if at.value == 0:
            at.value = ctypes.addressof(self.event)

    def offscreen(self, w, h, draw):
        """RGBA8 of what `draw` draws, as bytes from the bottom row up."""
        target = gpu.types.GPUOffScreen(w, h, format="RGBA8")
        with target.bind():
            fb = gpu.state.active_framebuffer_get()
            fb.clear(color=(0.0, 0.0, 0.0, 0.0))
            gpu.state.scissor_test_set(True)
            gpu.state.scissor_set(0, 0, w, h)
            draw()
            gpu.state.scissor_test_set(False)
            data = fb.read_color(0, 0, w, h, 4, 0, "UBYTE")
        data.dimensions = w * h * 4
        out = bytes(data)
        target.free()
        return out

    def area(self, a):
        """Lays out and draws an area's regions; [(region, w, h, rgba)]."""
        d = self.d
        self.ctx_area(self.c, a)
        for r in self.regions(a):
            if d.get("ARegion", r, "flag") & 1 << 10:
                continue
            self.ctx_region(self.c, r)
            self.layout(self.c, r)
        self.update_sizes(self.wm, self.win, a)
        out = []
        for n, r in enumerate(self.regions(a)):
            w, h = d.get("ARegion", r, "winx"), d.get("ARegion", r, "winy")
            hidden = d.get("ARegion", r, "flag") & (1 | 2 | 1 << 10)
            kind = d.get("ARegion", r, "regiontype")
            if w <= 1 or h <= 1 or hidden or (d.get("ScrArea", a, "spacetype") == 1 and kind == 0):
                continue
            self.ctx_region(self.c, r)
            rgba = self.offscreen(w, h, lambda: self.draw(self.c, r))
            found = self.buttons.of(r) if self.buttons else []
            view = d.get("View2D", r + d.members["ARegion"]["v2d"][0], "cur") if self.buttons else None
            out.append((n, kind, w, h, rgba, d.get("ARegion", r, "winrct"), found, view))
        self.ctx_region(self.c, None)
        self.ctx_area(self.c, None)
        return out


class Buttons:
    """Reads the buttons of regions out of the program's memory. Where a button keeps what is found
    with buttons made for it."""

    KINDS = 49

    def __init__(self, b):
        self.b, d = b, b.d
        f = b.i.function
        begin = f("ui::block_begin", P, P, P, P, ctypes.c_int)
        make = f("ui::uiDefIconTextBut", P, P, P, ctypes.c_int, P, ctypes.c_int, ctypes.c_int, ctypes.c_short,
                 ctypes.c_short, P, P)
        flag_on = f("ui::button_flag_enable", None, P, ctypes.c_int64)
        draw_on = f("ui::button_drawflag_enable", None, P, ctypes.c_int)
        self.keep = []
        region = next(r for a, _ in b.areas() for r in b.regions(a) if d.get("ARegion", r, "winx") > 50)
        b.ctx_region(b.c, region)
        block = begin(b.c, region, self.string("probe"), 0)
        made = []
        for kind, x, y, w, h, icon in ((1, 1234, 777, 333, 55, 321), (21, 4321, 888, 444, 66, 432)):
            of = ctypes.create_string_buffer(bytes([kind, 0, 0, 0]))
            text = self.ref("probe%d" % kind)
            self.keep.append(of)
            made.append((make(block, ctypes.addressof(of), icon, text, x, y, w, h, None, self.ref("")), kind, x, y, w, h, icon))
        size = 640

        def where(form, value, step=4):
            """The places where every button has its own value."""
            n = struct.calcsize(form)
            found = None
            for but in made:
                raw = ctypes.string_at(but[0], size)
                want = struct.pack(form, *value(but))
                at = {i for i in range(0, size - n, step) if raw[i:i + n] == want}
                found = at if found is None else found & at
            return sorted(found)

        self.rect = where("<4f", lambda m: (m[2], m[2] + m[4], m[3], m[3] + m[5]))[0]
        self.icon = where("<i", lambda m: (m[6],))[0]
        self.kind = where("<b", lambda m: (m[1],), 1)[0]
        strings = [i for i in range(8, size - 32, 8) if all((self.text(m[0] + i) or "").startswith("probe%d" % m[1]) for m in made)]
        self.drawn = strings[1]
        before = ctypes.string_at(made[0][0], size)
        flag_on(made[0][0], 1 << 33)
        after = ctypes.string_at(made[0][0], size)
        self.flag = next(i for i in range(0, size) if before[i] != after[i]) - 4
        draw_on(made[0][0], 1 << 26)
        last = ctypes.string_at(made[0][0], size)
        self.drawflag = next(i for i in range(0, size) if last[i] != after[i]) - 3
        raw = ctypes.string_at(block, 4096)
        self.list = None
        for i in range(0, 4000, 8):
            start, end = struct.unpack_from("<2Q", raw, i)
            if end - start == 16 and (ctypes.c_uint64 * 2).from_address(start)[:] == [m[0] for m in made]:
                self.list = i
                break
        self.name = next(i for i in range(0, 4000, 8) if self.text(block + i) == "probe")
        runtime = d.get("ARegion", region, "runtime")
        raw = ctypes.string_at(runtime, 1024)
        # A list with one block: it is the first and the last.
        self.blocks = next(i for i in range(0, 1008, 8) if struct.unpack_from("<2Q", raw, i) == (block, block))
        f("ui::blocklist_free", None, P, P)(b.c, region)
        b.ctx_region(b.c, None)

    def string(self, text):
        raw = text.encode()
        s = ctypes.create_string_buffer(32)
        ctypes.memmove(s, raw, len(raw))
        struct.pack_into("<2Q", s, 16, len(raw), 15)
        self.keep.append(s)
        return ctypes.addressof(s)

    def ref(self, text):
        raw = ctypes.create_string_buffer(text.encode())
        r = (ctypes.c_uint64 * 3)(ctypes.addressof(raw), len(raw.value), 0)
        self.keep += [raw, r]
        return ctypes.addressof(r)

    def text(self, at):
        size, cap = (ctypes.c_uint64 * 2).from_address(at + 16)
        if size > cap or cap > 1 << 20 or cap < 15:
            return None
        start = at if cap == 15 else ctypes.c_uint64.from_address(at).value
        return ctypes.string_at(start, size).decode("utf-8", "replace")

    def of(self, region):
        """[[block, [[kind, text, icon, flag, drawflag, xmin, xmax, ymin, ymax], ...]], ...]"""
        out = []
        block = ctypes.c_uint64.from_address(self.b.d.get("ARegion", region, "runtime") + self.blocks).value
        while block:
            start, end = (ctypes.c_uint64 * 2).from_address(block + self.list)
            rows = []
            for but in (ctypes.c_uint64 * ((end - start) // 8)).from_address(start) if end > start else ():
                rect = (ctypes.c_float * 4).from_address(but + self.rect)[:]
                rows.append([ctypes.c_int8.from_address(but + self.kind).value, self.text(but + self.drawn),
                             ctypes.c_int32.from_address(but + self.icon).value,
                             ctypes.c_int64.from_address(but + self.flag).value,
                             ctypes.c_int32.from_address(but + self.drawflag).value, *rect])
            out.append([self.text(block + self.name), rows])
            block = ctypes.c_uint64.from_address(block).value
        return out


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    folder, size, scale, workspace, path = argv[0], (1920, 1080), 1.0, None, None
    it = iter(argv[1:])
    for a in it:
        if a == "--size":
            size = tuple(int(x) for x in next(it).split("x"))
        elif a == "--scale":
            scale = float(next(it))
        elif a == "--buttons":
            continue
        elif a == "--workspace":
            workspace = next(it)
        else:
            path = os.path.abspath(a)
    os.makedirs(folder, exist_ok=True)
    b = Drawn()
    b.load(path)
    b.resize(*size, scale)
    b.ui_init()
    b.style_init()
    b.prepare()
    if workspace:
        names = [w.name for w in sorted(bpy.data.workspaces, key=lambda w: w.name)]
        b.step(["workspace", names.index(workspace)])
    b.refresh()
    places, buttons = [], []
    if "--buttons" in argv:
        b.buttons = Buttons(b)
    for n, (a, _) in enumerate(b.areas()):
        space = b.d.get("ScrArea", a, "spacetype")
        print("area", n, space, flush=True)
        for r, kind, w, h, rgba, rect, found, view in b.area(a):
            name = "%02d-%d-%d-%d.png" % (n, space, r, kind)
            write_png(os.path.join(folder, name), w, h, rgba)
            places.append([n, space, r, kind, *rect, name])
            buttons.append({"area": n, "editor": space, "region": r, "kind": kind, "size": [w, h],
                            "view": list(view or ()), "blocks": found})
            print("  region", r, kind, w, h, flush=True)
    with open(os.path.join(folder, "regions.json"), "w", newline="\n") as f:
        json.dump(places, f)
    if b.buttons:
        with open(os.path.join(folder, "buttons.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("[\n" + ",\n".join(json.dumps(r, separators=(",", ":")) for r in buttons) + "\n]\n")
    # Blender's own exit frees what was never set up as in a window.
    sys.stdout.flush()
    os._exit(0)


if __name__ == "__main__":
    main()
