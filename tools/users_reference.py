# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-2.0-or-later

"""How many users Blender counts for every ID of the test files, just after reading them.

blender.exe -b --factory-startup --python tools/users_reference.py -- OUT.json

{file: {code: {name: users}}}, `ID.us` after opening the file with its interface.
"""

import json
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from notifiers_reference import CODES  # noqa: E402

ROOT = os.path.join(HERE, "..")
FILES = ["assets/startup.blend"]
# Without a scene of its own: Blender makes one.
LIBRARIES = ("v503_modifiers_rig.blend",)
for folder in ("tests/data", "crates/makesrna/tests/data"):
    names = sorted(n for n in os.listdir(os.path.join(ROOT, folder)) if n[:4] == "v503" and n[-6:] == ".blend")
    FILES += [f"{folder}/{n}" for n in names if n not in LIBRARIES]
out = {}
for file in FILES:
    path = os.path.join(ROOT, file)
    bpy.ops.wm.open_mainfile(filepath=os.path.abspath(path), load_ui=True)
    of = {}
    for name in dir(bpy.data):
        for i in getattr(bpy.data, name) if isinstance(getattr(bpy.data, name), bpy.types.bpy_prop_collection) else ():
            if isinstance(i, bpy.types.ID):
                of.setdefault(CODES[i.id_type], {})[i.name] = i.users
    out[file] = of
with open(sys.argv[sys.argv.index("--") + 1], "w", encoding="utf-8", newline="\n") as f:
    json.dump(out, f, separators=(",", ":"), ensure_ascii=False, sort_keys=True)
    f.write("\n")
print({k: sum(len(x) for x in v.values()) for k, v in out.items()})
