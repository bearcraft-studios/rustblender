# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later

"""Writes the operators of Blender with the name and the text each has, one a line:
blender --background --factory-startup --python tools/dump_operators.py -- OUT.txt

Operators are registered by C++ code all over the editors; this takes their names from the
running program, so buttons can show them before the operators themselves are there."""

import sys

import bpy


def main():
    out = []
    for module in dir(bpy.ops):
        for name in dir(getattr(bpy.ops, module)):
            rna = getattr(getattr(bpy.ops, module), name).get_rna_type()
            text = [f"{module}.{name}", rna.name, rna.description]
            out.append("\t".join(t.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", " ") for t in text))
    out.sort()
    with open(sys.argv[sys.argv.index("--") + 1], "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print("operators", len(out))


main()
