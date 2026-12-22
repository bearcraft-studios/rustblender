# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Settings of a 3D view, one after the other over the same start.

overlay_reference.py's "switches" scene has Blender draw each; the test app/src/program/overlay_tests.rs runs
this in RustBlender and compares.
"""

import bpy

START = {
    "overlay.show_overlays": True, "overlay.show_extras": True, "overlay.show_outline_selected": True,
    "overlay.show_floor": True, "overlay.show_axis_x": True, "overlay.show_axis_y": True, "overlay.show_axis_z": False,
    "overlay.grid_scale": 1.0, "overlay.show_wireframes": False, "overlay.wireframe_threshold": 1.0,
    "overlay.show_face_orientation": False, "overlay.show_object_origins": False,
    "shading.type": "SOLID", "shading.light": "STUDIO", "shading.color_type": "MATERIAL",
    "shading.show_xray": False, "shading.xray_alpha": 0.5, "shading.show_xray_wireframe": True,
    "shading.show_shadows": False, "shading.show_cavity": False, "shading.show_object_outline": True,
    "shading.show_backface_culling": False, "shading.single_color": (0.8, 0.8, 0.8),
    "shading.background_type": "THEME", "shading.wireframe_color_type": "THEME",
}

SWITCHES = [
    ("start", {}),
    ("overlays_off", {"overlay.show_overlays": False}),
    ("floor_off", {"overlay.show_floor": False}),
    ("axes", {"overlay.show_axis_x": False, "overlay.show_axis_y": False, "overlay.show_axis_z": True}),
    ("grid_scale", {"overlay.grid_scale": 0.5}),
    ("wireframes", {"overlay.show_wireframes": True, "overlay.wireframe_threshold": 0.6}),
    ("wire_mode", {"shading.type": "WIREFRAME", "shading.wireframe_color_type": "OBJECT"}),
    ("face_orientation", {"overlay.show_face_orientation": True}),
    ("xray", {"shading.show_xray": True, "shading.xray_alpha": 0.3}),
    ("flat_random", {"shading.light": "FLAT", "shading.color_type": "RANDOM"}),
    ("matcap_object", {"shading.light": "MATCAP", "shading.color_type": "OBJECT"}),
    ("vertex", {"shading.color_type": "VERTEX"}),
    ("shadow_cavity", {"shading.show_shadows": True, "shading.show_cavity": True}),
    ("single", {
        "shading.color_type": "SINGLE", "shading.single_color": (0.9, 0.3, 0.1), "shading.background_type": "VIEWPORT",
        "shading.show_object_outline": False, "overlay.show_object_origins": True}),
]


def apply(n):
    areas = bpy.context.window_manager.windows[0].screen.areas
    space = [a for a in areas if a.type == "VIEW_3D"][0].spaces.active
    for path, value in {**START, **SWITCHES[n][1]}.items():
        owner, name = path.split(".")
        setattr(getattr(space, owner), name, value)
