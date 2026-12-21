# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later

"""Fixtures for the key maps and the 3D view's navigation, written by Blender itself.

blender.exe -b --factory-startup --python tools/keymap_reference.py -- OUT.json

- Every key map of the default key configuration: name, space, region, modal, item count.
- The items of the maps the interface handles so far, one line each.
- The modal key maps: the values their operator gives (`modal_event_values`) and each item's number.
- The 3D view's view after each navigation operator, from the start-up file's view each time.
"""

import json
import sys

import bpy

MAPS = (
    "Window", "Screen", "Screen Editing", "View2D", "View2D Buttons List", "User Interface",
    "Property Editor", "3D View Generic", "3D View", "Frames", "Object Mode", "Object Non-modal",
    "View3D Rotate Modal", "View3D Move Modal", "View3D Zoom Modal", "View3D Dolly Modal",
)


def item_line(kmi, modal):
    mods = "".join(
        f"{n}{getattr(kmi, a)}"
        for n, a in (("s", "shift"), ("c", "ctrl"), ("a", "alt"), ("o", "oskey"), ("h", "hyper"))
    )
    any_ = int(kmi.any)
    if kmi.any:
        mods = ""
    props = []
    if not modal and kmi.properties is not None:
        for p in kmi.properties.bl_rna.properties:
            if p.identifier == "rna_type" or not kmi.properties.is_property_set(p.identifier):
                continue
            v = getattr(kmi.properties, p.identifier)
            if hasattr(v, "__len__") and not isinstance(v, str):
                v = list(v) if not isinstance(v, set) else sorted(v)
            props.append(f"{p.identifier}={v}")
    head = kmi.propvalue if modal else kmi.idname
    return (
        f"{head} {kmi.type} {kmi.value} any{any_} {mods} km{kmi.key_modifier} dir{kmi.direction} "
        f"rep{int(kmi.repeat)} act{int(kmi.active)} [{', '.join(props)}]"
    )


def keymaps():
    # Without a window Blender doesn't load its key configuration: load it as the start does.
    bpy.utils.keyconfig_set(bpy.utils.preset_find("Blender", "keyconfig"))
    kc = bpy.context.window_manager.keyconfigs.active
    out = {"all": [], "items": {}, "modal": {}}
    for km in kc.keymaps:
        out["all"].append([km.name, km.space_type, km.region_type, int(km.is_modal), len(km.keymap_items)])
        if km.is_modal:
            # `km.modal_event_values` is the map's enum list (`modal_items`); an item's `propvalue`
            # is the identifier of its number, so the number is looked up in that list.
            values = [[v.identifier, v.value] for v in km.modal_event_values]
            number = dict((i, n) for i, n in values)
            out["modal"][km.name] = {
                "values": values,
                "names": [v.name for v in km.modal_event_values],
                "items": [number.get(kmi.propvalue, -1) for kmi in km.keymap_items],
            }
        if km.name in MAPS:
            out["items"][km.name] = [item_line(kmi, km.is_modal) for kmi in km.keymap_items]
    return out


def view_state(rv3d):
    # `view3d_viewmatrix_set` from the stored view (`RegionView3D.update` needs a GPU context).
    from mathutils import Matrix, Vector
    m = Matrix.Translation((0.0, 0.0, -rv3d.view_distance)) @ rv3d.view_rotation.to_matrix().to_4x4()
    m = m @ Matrix.Translation(-Vector(rv3d.view_location))
    return {
        "view_rotation": [round(x, 6) for x in rv3d.view_rotation],
        "view_location": [round(x, 6) for x in rv3d.view_location],
        "view_distance": round(rv3d.view_distance, 6),
        "view_perspective": rv3d.view_perspective,
        "is_orthographic_side_view": rv3d.is_orthographic_side_view,
        "view_matrix": [[round(x, 6) for x in row] for row in m],
    }


CALLS = (
    ("view_axis FRONT", "view_axis", {"type": 'FRONT'}),
    ("view_axis BACK", "view_axis", {"type": 'BACK'}),
    ("view_axis RIGHT", "view_axis", {"type": 'RIGHT'}),
    ("view_axis LEFT", "view_axis", {"type": 'LEFT'}),
    ("view_axis TOP", "view_axis", {"type": 'TOP'}),
    ("view_axis BOTTOM", "view_axis", {"type": 'BOTTOM'}),
    ("view_axis TOP align_active", "view_axis", {"type": 'TOP', "align_active": True}),
    ("view_orbit ORBITDOWN", "view_orbit", {"type": 'ORBITDOWN'}),
    ("view_orbit ORBITUP", "view_orbit", {"type": 'ORBITUP'}),
    ("view_orbit ORBITLEFT", "view_orbit", {"type": 'ORBITLEFT'}),
    ("view_orbit ORBITRIGHT", "view_orbit", {"type": 'ORBITRIGHT'}),
    ("view_orbit ORBITRIGHT 180", "view_orbit", {"type": 'ORBITRIGHT', "angle": 3.14159265}),
    ("view_roll LEFT", "view_roll", {"type": 'LEFT'}),
    ("view_persportho", "view_persportho", {}),
    ("view_selected", "view_selected", {}),
    ("view_all", "view_all", {"center": False}),
    ("view_all center", "view_all", {"center": True}),
    ("zoom in", "zoom", {"delta": 1}),
    ("zoom out", "zoom", {"delta": -1}),
    ("dolly in", "dolly", {"delta": 1}),
)


def views():
    bpy.context.preferences.view.smooth_view = 0
    win = bpy.context.window_manager.windows[0]
    area = next(a for a in win.screen.areas if a.type == 'VIEW_3D')
    region = next(r for r in area.regions if r.type == 'WINDOW')
    rv3d = area.spaces.active.region_3d
    start = (rv3d.view_rotation.copy(), rv3d.view_location.copy(), rv3d.view_distance, rv3d.view_perspective)
    out = {"region": [region.width, region.height], "lens": area.spaces.active.lens, "start": view_state(rv3d)}
    # The matrix the file stores (`RegionView3D.viewmat`, refreshed only by drawing): the steps
    # that turn about the view's axes read `viewinv` from it, not from the rotation.
    out["start"]["stored_view_matrix"] = [[round(x, 6) for x in row] for row in rv3d.view_matrix]
    for label, op, kwargs in CALLS:
        rv3d.view_rotation, rv3d.view_location, rv3d.view_distance, rv3d.view_perspective = start
        with bpy.context.temp_override(window=win, area=area, region=region):

            r = getattr(bpy.ops.view3d, op)(**kwargs)
        out[label] = dict(view_state(rv3d), result=sorted(r))
    return out


def main():
    path = sys.argv[sys.argv.index("--") + 1]
    data = {"keymaps": keymaps(), "views": views()}
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=0, sort_keys=True)


main()
