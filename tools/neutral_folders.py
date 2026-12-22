# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Keeps people's folders out of the .blend files that are committed (see the top of make_test_blends.py)."""

import os
import re

import bpy


def check(*outputs):
    """Stops unless every folder Blender writes into a file, and where the files go, is no one's own."""
    names = "USERPROFILE HOME HOMEPATH TEMP TMP BLENDER_USER_RESOURCES BLENDER_USER_CONFIG BLENDER_USER_SCRIPTS"
    places = {n: os.environ.get(n, "") for n in names.split()}
    places["the user's resources"] = bpy.utils.resource_path("USER")
    places["Blender"] = bpy.app.binary_path
    places["the scripts"] = os.path.abspath(__file__)
    places.update((o, os.path.abspath(o)) for o in outputs)
    own = [n for n, p in places.items() if re.search(r"(?i)[\\/](users|home)[\\/](?!public([\\/]|$))[^\\/]", p)]
    if own:
        raise SystemExit("in someone's folder, which the file would name (see make_test_blends.py): " + ", ".join(own))
