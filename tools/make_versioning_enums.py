# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes crates/blenloader/src/versioning/enums.rs: the enum values and defines the versioning
steps name (`e::SH_NODE_MIX`), read from the original's headers so none is typed by hand.

    python make_versioning_enums.py BLENDER_SRC [--check]

Run it after using a new name; --check only says whether the file is up to date.
"""

import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DIR = os.path.join(HERE, "..", "crates", "blenloader", "src", "versioning")


def headers(src):
    root = os.path.join(src, "source", "blender")
    out = []
    for pattern in ("makesdna/DNA_*.h", "blenkernel/BKE_*.h*", "makesrna/RNA_types*", "sequencer/*.hh",
                    "editors/include/*.hh", "nodes/*.hh"):
        out += sorted(glob.glob(os.path.join(root, pattern)))
    return out


def names_of(text):
    """(name, expression, enum) of every define and enumerator, an unset one counting on."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    text = re.sub(r"//[^\n]*", "", text)
    for m in re.finditer(r"^[ \t]*#[ \t]*define[ \t]+(\w+)[ \t]+(.+?)$", text.replace("\\\n", " "), re.M):
        yield m.group(1), m.group(2).strip(), None
    for m in re.finditer(r"enum\s+(?:class\s+)?(\w*)\s*(?::\s*[\w:]+\s*)?\{(.*?)\}", text, re.S):
        body = re.sub(r"^[ \t]*#.*$", "", m.group(2), flags=re.M)
        items, depth, item = [], 0, ""
        for c in body:
            depth += (c == "(") - (c == ")")
            if c == "," and depth == 0:
                items.append(item)
                item = ""
            else:
                item += c
        items.append(item)
        previous = None
        for item in items:
            item = re.sub(r"ENUM_MAX_NAME.*|DNA_DEPRECATED\w*", "", item).strip()
            parts = re.match(r"(\w+)\s*(?:=\s*(.+))?$", item, re.S)
            if not parts:
                continue
            value = parts.group(2) or ("0" if previous is None else "(%s)+1" % previous)
            yield parts.group(1), value, m.group(1)
            previous = parts.group(1)


def evaluate(table, name, depth=0):
    if name not in table or depth > 2000:
        return None
    expression = re.sub(r"static_cast<\w+>", "", " ".join(table[name][0].split()))

    def value(m):
        word = m.group(0)
        if re.match(r"0[xX]", word):
            return re.sub(r"[uUlL]+$", "", word)
        if word[0].isdigit():
            return re.sub(r"[uUlLfF]+$", "", word)
        v = evaluate(table, word, depth + 1)
        return "(%s)" % v if v is not None else word

    try:
        return eval(re.sub(r"\w+", value, expression), {"__builtins__": {}})  # noqa: S307
    except Exception:  # noqa: BLE001
        return None


def main():
    sys.setrecursionlimit(10000)
    table = {}
    for path in headers(sys.argv[1]):
        with open(path, encoding="utf-8", errors="replace") as f:
            for name, expression, _ in names_of(f.read()):
                table.setdefault(name, (expression, os.path.basename(path)))
    used = set()
    for path in glob.glob(os.path.join(DIR, "*.rs")):
        with open(path, encoding="utf-8") as f:
            used |= set(re.findall(r"\be::([A-Za-z]\w*)", f.read()))
    lines, missing = [], []
    for name in sorted(used):
        value = evaluate(table, name)
        if not isinstance(value, int):
            missing.append(name)
            continue
        if 0x7FFFFFFF < value <= 0xFFFFFFFF:
            value -= 1 << 32
        lines.append((table[name][1], name, value))
    if missing:
        print("not found: " + ", ".join(missing))
    out = ["// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.",
           "// SPDX-FileCopyrightText: 2026 BlenderCraft authors", "//",
           "// SPDX-License-Identifier: GPL-2.0-or-later", "//",
           "// Made by tools/make_versioning_enums.py from the original's headers (v5.3.1); don't edit.", "",
           "//! The enum values and defines of the original that versioning steps use, with their names.", "",
           "#![allow(non_upper_case_globals)]"]
    current = None
    for header, name, value in sorted(lines):
        if header != current:
            out += ["", "// " + header]
            current = header
        kind = "u64" if value > 0x7FFFFFFF else "i32"
        out.append("pub const %s: %s = %d;" % (name, kind, value))
    text = "\n".join(out) + "\n"
    target = os.path.join(DIR, "enums.rs")
    old = open(target, encoding="utf-8").read() if os.path.exists(target) else ""
    if "--check" in sys.argv:
        print("up to date" if old == text else "out of date")
        return 0 if old == text else 1
    with open(target, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("%d values" % len(lines))
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
