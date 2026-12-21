# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""Fixtures for the switches of collections (`rna_LayerCollection_*_set`, `rna_Collection_hide_*_set`
and their updates, makesrna/intern/rna_layer.cc and rna_collection.cc), written by Blender.

blender.exe -b --factory-startup --python tools/collection_switches_reference.py -- OUT_DIR

Writes v503_collections.blend, a scene of nested collections of which one is shown twice, and
v503_collections.txt: 300 switches set one after the other. A line is the layer collection's place
(depth first, the scene's own is 0), the switch, the value, and then every layer collection's
switches in the order of SWITCHES. The names of folders are blanked in the file.
"""

import os
import random
import sys

import bpy
import zstandard

SWITCHES = [
    "exclude", "holdout", "indirect_only", "hide_viewport",
    "collection.hide_select", "collection.hide_viewport", "collection.hide_render",
]


def walk(lc):
    yield lc
    for child in lc.children:
        yield from walk(child)


def owner(lc, switch):
    return (lc.collection, switch.split(".")[1]) if "." in switch else (lc, switch)


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    made = {}
    for name, parent in [("A", None), ("B", "A"), ("C", "B"), ("D", "B"), ("E", None), ("F", "E"), ("G", None)]:
        made[name] = bpy.data.collections.new(name)
        (made[parent] if parent else scene.collection).children.link(made[name])
        made[name].objects.link(bpy.data.objects.new("In " + name, None))
    made["E"].children.link(made["B"])

    path = os.path.join(out, "v503_collections.blend")
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=False)
    with open(path, "rb") as f:
        data = f.read()
    home = os.path.expanduser("~")
    for folder in (os.path.dirname(os.path.abspath(path)), home):
        for name in {folder, folder.replace("\\", "/")}:
            data = data.replace(name.encode(), b"x" * len(name.encode()))
    if os.path.basename(home).lower().encode() in data.lower():
        raise SystemExit("the user's folder is still named in the file")
    with open(path, "wb") as f:
        f.write(zstandard.ZstdCompressor(level=19).compress(data))

    root = bpy.context.view_layer.layer_collection
    rng = random.Random(5)
    lines = []
    for _ in range(300):
        all_ = list(walk(root))
        at = rng.randrange(len(all_))
        # Excluding is the one with rules of its own.
        switch = rng.choice(SWITCHES + ["exclude"] * 5)
        value = rng.random() < 0.55
        setattr(*owner(all_[at], switch), value)
        bpy.context.view_layer.update()
        state = ["".join(str(int(getattr(*owner(lc, s)))) for s in SWITCHES) for lc in walk(root)]
        lines.append(" ".join([str(at), switch, str(int(value))] + state))
    with open(os.path.join(out, "v503_collections.txt"), "w", newline="\n") as f:
        f.write("\n".join(lines) + "\n")


main()
