# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes a font for tests: made-up letters whose outlines are known, so that no one else's font is needed.

    python make_test_font.py OUT.ttf OUT.json

The letters are rings of points at random, some of which only pull (as in TrueType). The JSON has what a
reader of the font finds: {"face": [ascender, descender, lowest, highest], "letters": {code: [advance,
[x_min, y_min, x_max, y_max], [[[x, y, on the outline], ...], ...]]}}.
"""

import json
import math
import random
import struct
import sys

UNITS, ASCENDER, DESCENDER = 1000, 820, -230
BLANKS = {32: 280}
MARKS = [0x301, 0x316]


def ring(r, x, y, width, height, count, clockwise):
    """Points around an ellipse, not evenly, whole numbers."""
    out = []
    for i in range(count):
        a = math.tau * (i + r.uniform(-0.3, 0.3)) / count
        size = r.uniform(0.7, 1.0)
        out.append([round(x + width / 2 * size * math.cos(a)), round(y + height / 2 * size * math.sin(a)), r.random() < 0.6])
    return out[::-1] if clockwise else out


def letters():
    r = random.Random(540)
    codes = [*range(33, 127), 0xE9, 0xC9, 0xDF, 0x3B1, 0x391, *MARKS]
    out = {code: [advance, [0, 0, 0, 0], []] for code, advance in BLANKS.items()}
    for code in codes:
        if code in MARKS:
            rings = [ring(r, -200, 700 if code == 0x301 else -120, 140, 90, 4, True)]
            advance = 0
        else:
            width, height = r.randrange(200, 800), r.randrange(300, 800)
            x, y = width / 2 + r.randrange(20, 80), height / 2 - r.randrange(0, 150)
            rings = [ring(r, x, y, width, height, r.randrange(3, 12), True)]
            if r.random() < 0.5:
                rings.append(ring(r, x, y, width * 0.4, height * 0.4, r.randrange(3, 7), False))
            advance = width + r.randrange(60, 140)
        points = [p for c in rings for p in c]
        xs, ys = [p[0] for p in points], [p[1] for p in points]
        out[code] = [advance, [min(xs), min(ys), max(xs), max(ys)], rings]
    return out


def glyph(letter):
    _, (x_min, y_min, x_max, y_max), rings = letter
    if not rings:
        return b""
    ends, points = [], []
    for c in rings:
        points += c
        ends.append(len(points) - 1)
    data = struct.pack(">hhhhh", len(rings), x_min, y_min, x_max, y_max)
    data += struct.pack(f">{len(ends)}HH", *ends, 0)
    data += bytes(int(on) for _, _, on in points)
    for axis in (0, 1):
        before = 0
        for p in points:
            data += struct.pack(">h", p[axis] - before)
            before = p[axis]
    return data + bytes(-len(data) % 4)


def font(letters):
    codes = sorted(letters)
    glyphs = [b""] + [glyph(letters[c]) for c in codes]
    metrics = [(500, 0)] + [(letters[c][0], letters[c][1][0]) for c in codes]
    lowest, highest = min(v[1][1] for v in letters.values()), max(v[1][3] for v in letters.values())
    left, right = min(v[1][0] for v in letters.values()), max(v[1][2] for v in letters.values())
    offsets = [0]
    for g in glyphs:
        offsets.append(offsets[-1] + len(g))
    # Characters to letters: one segment each, and the end.
    starts = codes + [0xFFFF]
    count = len(starts)
    deltas = [(i + 1 - c) & 0xFFFF for i, c in enumerate(codes)] + [1]
    search = 2 * 2 ** int(math.log2(count))
    segments = struct.pack(">HHHH", count * 2, search, int(math.log2(search / 2)), count * 2 - search)
    segments += struct.pack(f">{count}HH{count}H{count}H{count}H", *starts, 0, *starts, *deltas, *[0] * count)
    cmap = struct.pack(">HHHHI", 0, 1, 3, 1, 12) + struct.pack(">HHH", 4, len(segments) + 6, 0) + segments
    strings = [(1, "Blendercraft Test"), (2, "Regular"), (4, "Blendercraft Test"), (6, "BlendercraftTest")]
    text = b"".join(s.encode("utf-16-be") for _, s in strings)
    name, at = struct.pack(">HHH", 0, len(strings), 6 + 12 * len(strings)), 0
    for number, s in strings:
        name += struct.pack(">HHHHHH", 3, 1, 0x409, number, len(s) * 2, at)
        at += len(s) * 2
    tables = {
        "cmap": cmap,
        "glyf": b"".join(glyphs),
        "head": struct.pack(">IIIIHHqqhhhhHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 3, UNITS, 0, 0, left, lowest, right, highest,
                            0, 8, 2, 1, 0),
        "hhea": struct.pack(">IhhhHhhhhhhhhhhhH", 0x10000, ASCENDER, DESCENDER, 0, max(m[0] for m in metrics), 0, 0, right, 1, 0,
                            0, 0, 0, 0, 0, 0, len(metrics)),
        "hmtx": b"".join(struct.pack(">Hh", *m) for m in metrics),
        "loca": struct.pack(f">{len(offsets)}I", *offsets),
        "maxp": struct.pack(">IHHHHHHHHHHHHHH", 0x10000, len(glyphs), 40, 4, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0),
        "name": name + text,
        "post": struct.pack(">IIhhIIIII", 0x30000, 0, -100, 50, 0, 0, 0, 0, 0),
    }

    def checksum(data):
        data += bytes(-len(data) % 4)
        return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF

    n = len(tables)
    search = 16 * 2 ** int(math.log2(n))
    out = struct.pack(">IHHHH", 0x10000, n, search, int(math.log2(n)), n * 16 - search)
    at, body = 12 + 16 * n, b""
    for tag, data in sorted(tables.items()):
        out += struct.pack(">4sIII", tag.encode(), checksum(data), at + len(body), len(data))
        body += data + bytes(-len(data) % 4)
    return out + body, [ASCENDER, DESCENDER, lowest, highest]


if __name__ == "__main__":
    made = letters()
    file, face = font(made)
    with open(sys.argv[1], "wb") as f:
        f.write(file)
    with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as f:
        json.dump({"face": face, "letters": {str(c): v for c, v in made.items()}}, f, separators=(",", ":"))
        f.write("\n")
