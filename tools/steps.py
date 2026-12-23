# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Runs the steps of a script of tests/data in Blender and writes what is left after each."""

import json
import os


def run(name, results):
    """`name`.py has functions in `steps`, a list `log`, and `state`, which fills it."""
    names = {}
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../tests/data", name + ".py"), encoding="utf-8") as f:
        exec(compile(f.read(), name + ".py", "exec"), names)
    told = []
    for step in names["steps"]:
        names["log"].clear()
        step()
        names["state"]()
        told.append([step.__name__, [repr(x) for x in names["log"]]])
    with open(results, "w", encoding="utf-8", newline="\n") as f:
        f.write("[\n" + ",\n".join(json.dumps(s, ensure_ascii=False) for s in told) + "\n]\n")
