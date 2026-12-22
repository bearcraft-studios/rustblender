# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Changes settings of the objects, lights and cameras of overlay_reference.py's "edited" scene.

Blender runs it between the pictures before and after; the test app/src/program/overlay_tests.rs runs it on the
file from before and compares what is drawn with the picture from after.
"""

import bpy

ob = bpy.data.objects
ob["boxed"].display_type = "BOUNDS"
ob["boxed"].display_bounds_type = "CYLINDER"
ob["wired"].display_type = "WIRE"
ob["in front"].show_in_front = True
ob["in front"].show_axis = True
ob["colored"].color = (0.1, 0.7, 0.2, 1.0)
ob["colored"].show_wire = True
ob["round"].show_bounds = True
ob["round"].display_bounds_type = "SPHERE"
ob["empty"].empty_display_type = "CUBE"
ob["empty"].empty_display_size = 0.6
ob["field"].field.strength = 3.0
ob["field"].field.use_max_distance = True
ob["field"].field.distance_max = 0.9

la = bpy.data.lights
la["POINT"].shadow_soft_size = 0.6
la["SPOT"].spot_size = 1.3
la["SPOT"].spot_blend = 0.6
la["SPOT"].show_cone = True
la["AREA"].shape = "ELLIPSE"
la["AREA"].size = 1.4
la["AREA"].size_y = 0.6

cam = bpy.data.cameras["camera"]
cam.lens = 28.0
cam.shift_x = 0.1
cam.display_size = 1.1
cam.clip_end = 5.0
cam.show_limits = True
cam.show_mist = True
cam.dof.focus_distance = 2.0
mist = bpy.data.scenes["Scene"].world.mist_settings
mist.start = 1.0
mist.depth = 3.0

probe = bpy.data.lightprobes["probe"]
probe.influence_distance = 1.8
probe.falloff = 0.5
