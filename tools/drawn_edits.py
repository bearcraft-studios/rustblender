# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Changes the images, point cloud, curves and display settings of overlay_reference.py's "drawn" scene.

Blender runs it between the pictures before and after; the test app/src/program/overlay_tests.rs runs it on the
file from before and compares what is drawn with the picture from after.
"""

import bpy

images = bpy.data.images
materials = bpy.data.materials


def texture(name):
    return materials[name].node_tree.nodes["Image Texture"]


texture("swapped").image = images["checks"]
texture("sampled").interpolation = "Closest"
texture("sampled").extension = "CLIP"
images["see through"].alpha_mode = "NONE"

bpy.data.objects["picture"].data = images["checks"]
background = bpy.data.cameras["camera"].background_images[0]
background.image = images["ramp"]
background.alpha = 0.9

points = bpy.data.pointclouds["points"].attributes
for i in range(0, 40, 3):
    points["position"].data[i].vector[2] += 0.8
    points["radius"].data[i].value = 0.2

curves = bpy.data.hair_curves["curves"].attributes
for i in range(0, 72, 6):
    curves["position"].data[i + 5].vector[0] += 0.5
    curves["radius"].data[i].value = 0.12

scene = bpy.data.scenes["Scene"]
scene.render.hair_type = "CYLINDER"
scene.display.light_direction = (0.8, -0.2, 0.56)
scene.display.shadow_shift = 0.3
scene.display.matcap_ssao_distance = 1.5
