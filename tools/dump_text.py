# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""What Blender's text drawing (blenfont) makes of strings, fonts, sizes and icons.

Run inside a headless Blender 5.3.1 (Windows, with its blender.pdb):

    blender -b --factory-startup -noaudio --python-exit-code 1 --python tools/dump_text.py -- OUT.jsonl [--pixels]

Each line is one state of a font (which font, size, weight, flags) with what it makes of strings:
widths, boxes and the checksum of the coverage it draws (`--pixels`: the coverage itself, for
looking for differences), or one size of all icons. `crates/blenfont/tests/blender_text.rs`
compares.
"""

import base64
import ctypes
import json
import os
import sys
import zlib
from ctypes import c_bool, c_char_p, c_float, c_int, c_size_t, c_uint, c_void_p as P

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_internals import Internals  # noqa: E402

BOLD, ITALIC, MONOSPACED = 1 << 11, 1 << 12, 1 << 13
HINTING_NONE, HINTING_FULL, SUBPIXELAA = 1 << 8, 1 << 10, 1 << 18

# Words of interfaces in many scripts, our own; and letters one by one.
WORDS = [
    "Cube", "Transform", "Location X", "Rotation", "Object Mode", "View Layer", "AVAToyWaTe", "1.000", "0 m", "360\u00b0",
    "File  Edit", "iiiiiiiiii", "MMMMMM", "(a+b)*[c]/{d}", "\"quoted\" 'text'", "#8 & 50% @ ~^_|\\", "f\u00fcr \u00c4pfel",
    "\u00e9t\u00e9 gar\u00e7on \u00f1and\u00fa", "\u017b\u00f3\u0142\u0107 g\u0119\u015bl\u0105 ja\u017a\u0144",
    "\u041a\u0443\u0431 \u0438 \u0441\u0432\u0435\u0442", "\u039a\u03cd\u03b2\u03bf\u03c2", "\u7acb\u65b9\u4f53\u306e\u5f62",
    "\ud050\ube0c \ubaa8\uc591", "\u7acb\u65b9\u4f53", "\u05e7\u05d5\u05d1\u05d9\u05d9\u05d4", "\u0645\u0643\u0639\u0628",
    "\u0918\u0928", "\u0e25\u0e39\u0e01\u0e1a\u0e32\u0e28\u0e01\u0e4c", "\u10d9\u10e3\u10d1\u10d8", "\u056d\u0578\u0580",
    "a\u0301e\u0300o\u0308\u0323", "\u2190\u2192\u2191\u2193 \u00d7\u00f7\u2212\u00b1", "\u2211\u222b\u221a\u221e\u2260",
    "\u25b6\u25cf\u25a0\u2605\u2713\u2717", "\U0001f600\U0001f4a1", "tab\there", "a\u00a0b\u2003c", "\u0bae\u0bb4\u0bc8",
    "\u0c17\u0c28\u0c02", "\u178a\u17bb\u17c6", "\u1218\u1295\u12a9", "\u2026\u2018\u2019\u201c\u201d\u2013\u2014", "",
]
SYMBOLS = list("\u2190\u2192\u2191\u2193\u00d7\u00f7\u2212\u00b1\u2211\u222b\u221a\u221e\u2260\u25b6\u25cf\u25a0\u2605\u2713\u2717\u2026")
LETTERS = [chr(c) for c in [*range(32, 127), *range(0xA0, 0x180), *range(0x391, 0x3CA), *range(0x410, 0x450)]]


class Text:
    def __init__(self):
        i = self.i = Internals()
        f = i.function
        f("ui::style_init", None)()
        self.enable = f("BLF_enable", None, c_int, c_int)
        self.disable = f("BLF_disable", None, c_int, c_int)
        self.size = f("BLF_size", None, c_int, c_float)
        self.weight = f("BLF_character_weight", None, c_int, c_int)
        self.default_weight = f("BLF_default_weight", c_int, c_int)
        self.boundbox = f("BLF_boundbox", None, c_int, c_char_p, c_size_t, P, P)
        self.width = f("BLF_width", c_float, c_int, c_char_p, c_size_t, P)
        self.facts = [f(n, c_int, c_int) for n in
                      ("BLF_height_max", "BLF_width_max", "BLF_ascender", "BLF_descender")]
        self.fixed = f("BLF_fixed_width", c_float, c_int)
        self.position = f("BLF_position", None, c_int, c_float, c_float, c_float)
        self.buffer = f("BLF_buffer", None, c_int, P, P, c_int, c_int, c_int, P)
        self.color = f("BLF_buffer_col", None, c_int, P)
        self.draw = f("BLF_draw_buffer", None, c_int, c_char_p, c_size_t, P)
        self.wrap = f("BLF_wordwrap", None, c_int, c_int, c_int)
        self.to_strlen = f("BLF_width_to_strlen", c_size_t, c_int, c_char_p, c_size_t, c_float, P)
        self.to_rstrlen = f("BLF_width_to_rstrlen", c_size_t, c_int, c_char_p, c_size_t, c_float, P)
        self.from_cursor = f("BLF_str_offset_from_cursor_position", c_size_t, c_int, c_char_p, c_size_t, c_int)
        self.to_cursor = f("BLF_str_offset_to_cursor", c_int, c_int, c_char_p, c_size_t, c_size_t, c_int)
        self.cache_clear = f("BLF_cache_clear", None)
        self.icon = f("BLF_svg_icon_bitmap", P, P, c_uint, c_float, P, P, c_bool, P)
        self.font = {"ui": 0, "mono": ctypes.c_int.from_address(i.address["blf_mono_font"]).value}

    def drawn(self, font, text, box):
        """The coverage of a string as rows from the bottom, 2 pixels around its box."""
        w, h = box[1] - box[0] + 4, box[3] - box[2] + 4
        data = ctypes.create_string_buffer(w * h)
        self.position(font, 2.0 - box[0], 2.0 - box[2], 0.0)
        self.buffer(font, None, ctypes.addressof(data), w, h, 1, None)
        self.color(font, ctypes.addressof((c_float * 4)(1.0, 1.0, 1.0, 1.0)))
        self.draw(font, text, len(text), None)
        self.buffer(font, None, None, 0, 0, 4, None)
        self.position(font, 0.0, 0.0, 0.0)
        return w, h, data.raw

    def measure(self, font, text, pixels):
        raw = text.encode("utf-8")
        box = (c_int * 4)()
        info = (c_int * 2)()
        self.boundbox(font, raw, len(raw), ctypes.addressof(box), ctypes.addressof(info))
        w, h, data = self.drawn(font, raw, list(box))
        row = [text, self.width(font, raw, len(raw), None), info[1], *box, zlib.crc32(data)]
        if pixels:
            row.append(base64.b64encode(zlib.compress(data)).decode())
        return row


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    pixels = "--pixels" in argv
    t = Text()
    out = open(argv[0], "w", encoding="utf-8", newline="\n")

    def put(entry):
        out.write(json.dumps(entry, separators=(",", ":")) + "\n")

    states = [("ui", s, None, SUBPIXELAA) for s in (5, 8, 9, 10, 11, 11.5, 12, 13.2, 14, 16.5, 18, 22, 27.5, 33, 44)]
    states += [("ui", 11, w, SUBPIXELAA) for w in (100, 300, 500, 700, 900)]
    states += [("ui", 11, None, SUBPIXELAA | BOLD), ("ui", 22, None, SUBPIXELAA | BOLD), ("ui", 11, None, SUBPIXELAA | ITALIC),
               ("ui", 11, None, 0), ("ui", 11, None, SUBPIXELAA | HINTING_NONE), ("ui", 22, None, SUBPIXELAA | HINTING_NONE),
               ("ui", 11, None, SUBPIXELAA | HINTING_FULL)]
    states += [("mono", s, None, SUBPIXELAA) for s in (10, 11, 12, 22)]
    states += [("mono", 11, None, SUBPIXELAA | BOLD), ("mono", 11, None, SUBPIXELAA | ITALIC)]
    for name, size, weight, flags in states:
        font = t.font[name]
        t.disable(font, BOLD | ITALIC | HINTING_NONE | HINTING_FULL | SUBPIXELAA)
        t.enable(font, flags)
        # The caches of glyphs don't know the kind of hinting.
        t.cache_clear()
        t.size(font, size)
        t.weight(font, weight or t.default_weight(font))
        texts = WORDS + SYMBOLS + (LETTERS if size in (11, 22) else LETTERS[:95:7])
        entry = {"font": name, "size": size, "weight": weight or 0, "flags": flags,
                 "facts": [f(font) for f in t.facts] + [t.fixed(font)],
                 "rows": [t.measure(font, s, pixels) for s in texts]}
        long = "The quick_brown fox,\njumps over-the lazy dog. x/y/z=1"
        raw = long.encode()
        info = (c_int * 2)()
        wraps = []
        for width in (40, 90, 200):
            for mode in (0, 1, 2, 4):
                t.enable(font, 1 << 6)
                t.wrap(font, width, mode)
                box = (c_int * 4)()
                t.boundbox(font, raw, len(raw), ctypes.addressof(box), ctypes.addressof(info))
                t.disable(font, 1 << 6)
                wraps.append([width, mode, *info, *box])
        got = c_float()
        cuts = []
        for width in (0, 7, 33, 60, 120, 1000):
            a = t.to_strlen(font, raw, len(raw), width, ctypes.addressof(got))
            b = got.value
            c = t.to_rstrlen(font, raw, len(raw), width, ctypes.addressof(got))
            cuts.append([width, a, b, c, got.value, t.from_cursor(font, raw, len(raw), width),
                         t.to_cursor(font, raw, len(raw), min(width, len(raw)), 1)])
        entry["long"] = long
        entry["wraps"] = wraps
        entry["cuts"] = cuts
        put(entry)
        print("text", name, size, weight, flags, flush=True)

    items = bpy.types.UILayout.bl_rna.functions["prop"].parameters["icon"].enum_items
    for size, color in ((16.0, False), (20.0, False), (32.0, False), (48.0, True)):
        rows = []
        for item in items:
            if item.value == 0:
                continue
            array = ctypes.create_string_buffer(256)
            w, h = c_int(), c_int()
            none = ctypes.create_string_buffer(32)
            t.icon(ctypes.addressof(array), item.value, size, ctypes.addressof(w), ctypes.addressof(h), color,
                   ctypes.addressof(none))
            data, n = ctypes.c_uint64.from_buffer(array, 0).value, ctypes.c_int64.from_buffer(array, 8).value
            raw = ctypes.string_at(data, n) if n > 0 else b""
            row = [item.identifier.lower(), w.value, h.value, zlib.crc32(raw)]
            if pixels:
                row.append(base64.b64encode(zlib.compress(raw)).decode())
            rows.append(row)
        put({"icons": size, "color": color, "rows": rows})
        print("icons", size, color, len(rows), flush=True)
    out.close()
    # Blender's own exit frees what was never set up as in a window.
    sys.stdout.flush()
    os._exit(0)


if __name__ == "__main__":
    main()
