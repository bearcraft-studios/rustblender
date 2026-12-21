# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later

"""Fixtures for the bounds the 3D view frames (`BKE_object_minmax` through `view3d.view_all` and
`view3d.view_selected`), written by Blender itself.

blender.exe -b --factory-startup [FILE.blend] --python tools/view_bounds_reference.py -- OUT.json LABEL

Adds LABEL to OUT.json (kept when it is there): the first 3D view's region, lens, clipping and
view; each object's type, evaluated local bounds (`bound_box`), world matrix, visibility and
selection; the view after `view_selected` with only that object selected; and the view after
`view_all` and `view_selected` with the file's own selection. Smooth view is off.
"""

import json
import os
import sys

import bpy


def r(values):
    return [round(x, 6) for x in values]


def view_state(rv3d):
    return {
        "view_rotation": r(rv3d.view_rotation),
        "view_location": r(rv3d.view_location),
        "view_distance": round(rv3d.view_distance, 6),
        "view_perspective": rv3d.view_perspective,
    }


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    path, label = args[0], args[1]
    bpy.context.preferences.view.smooth_view = 0
    win = bpy.context.window_manager.windows[0]
    area = next(a for a in win.screen.areas if a.type == 'VIEW_3D')
    region = next(rg for rg in area.regions if rg.type == 'WINDOW')
    space = area.spaces.active
    rv3d = space.region_3d
    start = (rv3d.view_rotation.copy(), rv3d.view_location.copy(), rv3d.view_distance, rv3d.view_perspective)

    def reset():
        rv3d.view_rotation, rv3d.view_location, rv3d.view_distance, rv3d.view_perspective = start

    def call(op):
        reset()
        with bpy.context.temp_override(window=win, area=area, region=region):
            getattr(bpy.ops.view3d, op)()
        return view_state(rv3d)

    out = {
        "region": [region.width, region.height],
        "lens": space.lens,
        "clip": [space.clip_start, space.clip_end],
        "start": view_state(rv3d),
        "view_all": call("view_all"),
        "view_selected": call("view_selected"),
        "objects": {},
    }
    layer = bpy.context.view_layer
    selected = {ob.name for ob in layer.objects if ob.select_get()}
    dg = bpy.context.evaluated_depsgraph_get()
    for ob in layer.objects:
        ob_eval = ob.evaluated_get(dg)
        corners = [list(c) for c in ob_eval.bound_box]
        has_bounds = ob.type in {'MESH', 'CURVE', 'SURFACE', 'FONT', 'META', 'LATTICE', 'ARMATURE',
                                 'CURVES', 'POINTCLOUD', 'VOLUME', 'GREASEPENCIL', 'LIGHT_PROBE'}
        entry = {
            "type": ob.type,
            "visible": ob.visible_get(),
            "selected": ob.name in selected,
            "matrix_world": [r(row) for row in ob_eval.matrix_world],
            "bound_box": [r(corners[0]), r(corners[6])] if has_bounds else None,
        }
        for other in layer.objects:
            other.select_set(other == ob)
        entry["view_selected"] = call("view_selected") if ob.visible_get() else None
        out["objects"][ob.name] = entry
        dg = bpy.context.evaluated_depsgraph_get()
    for ob in layer.objects:
        ob.select_set(ob.name in selected)
    reset()
    data = {}
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
    data[label] = out
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(data, f, indent=0, sort_keys=True)


main()
