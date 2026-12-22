# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Who Blender's `bpy.msgbus` tells what, for tests/data/msgbus_steps.py.

    blender -b --factory-startup --python-exit-code 1 --python msgbus_reference.py -- tests/data/msgbus_steps.json
"""

import json
import os
import sys
from ctypes import c_void_p as P

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from draw_ui import Drawn  # noqa: E402

d = Drawn()
d.load(os.path.abspath(os.path.join(HERE, "../assets/startup.blend")))
d.prepare()
handle = d.i.function("wm_event_do_notifiers", None, P)
names = {}
with open(os.path.join(HERE, "../tests/data/msgbus_steps.py"), encoding="utf-8") as f:
    exec(compile(f.read(), "msgbus_steps.py", "exec"), names)
out = []
for step in names["steps"]:
    names["log"].clear()
    step()
    # What a callback changes is told the next time round.
    handle(d.c)
    handle(d.c)
    out.append([step.__name__, list(names["log"])])
with open(sys.argv[sys.argv.index("--") + 1], "w", encoding="utf-8", newline="\n") as f:
    f.write("[\n" + ",\n".join(json.dumps(s) for s in out) + "\n]\n")
