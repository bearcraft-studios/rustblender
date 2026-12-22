# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes small scenes for the overlays of the 3D view and draws them as the original does.

    blender -b --factory-startup --python tools/overlay_reference.py -- OUT_DIR WIDTH HEIGHT [--png] [SCENE/MODE,...]

The 3D view is drawn off screen with `GPUOffScreen.draw_view3d`, which needs no window, overlays
and colour management on. Each scene holds one group of overlays; each mode turns on some of them.
Writes SCENE.MODE.f32 (RGBA as shown on the display, 0 to 1, top row first) or .png, and
SCENE.MODE.blend: the scene with its view set up that way. For files to commit, run it with all folders neutral, as
the top of make_test_blends.py says.
"""

import ctypes
import math
import os
import struct
import sys
import zlib

import bpy
import gpu
import numpy as np
from mathutils import Euler, Matrix, Vector

# Every overlay a mode does not name is off.
OFF = {
    "show_floor": False, "show_ortho_grid": False, "show_axis_x": False, "show_axis_y": False, "show_axis_z": False,
    "show_cursor": False, "show_outline_selected": False, "show_object_origins": False,
    "show_object_origins_all": False, "show_relationship_lines": False, "show_extras": False, "show_bones": False,
    "show_motion_paths": False, "show_wireframes": False, "show_face_orientation": False, "show_text": False,
    "show_stats": False, "show_annotation": False, "show_light_colors": False,
    "show_fade_inactive": False, "show_xray_bone": False, "grid_scale": 1.0, "grid_subdivisions": 10,
    "wireframe_threshold": 1.0, "wireframe_opacity": 1.0,
    "show_faces": False, "show_face_center": False, "show_edge_seams": False, "show_edge_sharp": False,
    "show_edge_crease": False, "show_edge_bevel_weight": False, "show_face_normals": False,
    "show_vertex_normals": False, "show_split_normals": False, "use_normals_constant_screen_size": False,
    "normals_length": 0.1, "show_retopology": False,
}
GRID = {"show_floor": True, "show_axis_x": True, "show_axis_y": True}
EXTRAS = {"show_extras": True}


def link(name, data=None, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), select=False):
    o = bpy.data.objects.new(name, data)
    o.location, o.rotation_euler, o.scale = loc, Euler(rot), scale
    bpy.context.scene.collection.objects.link(o)
    o.select_set(select)
    return o


def mesh(kind, name, size=1.0, smooth=False):
    import bmesh

    bm = bmesh.new()
    if kind == "cube":
        bmesh.ops.create_cube(bm, size=size)
    elif kind == "sphere":
        bmesh.ops.create_uvsphere(bm, u_segments=24, v_segments=12, radius=size / 2)
    elif kind == "monkey":
        bmesh.ops.create_monkey(bm)
    elif kind == "plane":
        bmesh.ops.create_grid(bm, x_segments=3, y_segments=3, size=size / 2)
    else:
        raise ValueError(kind)
    m = bpy.data.meshes.new(name)
    bm.to_mesh(m)
    bm.free()
    if smooth:
        m.shade_smooth()
    return m


def scene_grid():
    link("cube", mesh("cube", "cube", 2.0), (0, 0, 0.4))
    link("ground", mesh("plane", "ground", 4.0), (3, 2, 0))
    return {
        "floor": GRID,
        "axes": {"show_axis_x": True, "show_axis_y": True, "show_axis_z": True},
        "scale": {**GRID, "grid_scale": 0.5, "grid_subdivisions": 4},
        "xray": {**GRID, "shading.show_xray": True},
        "wire": {**GRID, "shading.type": "WIREFRAME"},
        "top_ortho": {"show_ortho_grid": True, **GRID, "view": "TOP"},
        "front_ortho": {"show_ortho_grid": True, **GRID, "view": "FRONT"},
        "user_ortho": {**GRID, "view": "ORTHO"},
        "cursor": {**GRID, "show_cursor": True},
        "background_world": {"shading.background_type": "WORLD"},
        "background_viewport": {"shading.background_type": "VIEWPORT"},
    }


def scene_objects():
    active = link("active", mesh("monkey", "monkey", smooth=True), (0, 0, 0.6), select=True)
    link("selected", mesh("cube", "cube", 1.4), (2.4, 0.3, 0.7), (0, 0, 0.5), select=True)
    link("beside", mesh("sphere", "sphere", 1.6), (-2.5, 0.2, 0.8))
    link("flat", mesh("plane", "flat", 2.0), (0, 2.6, 0.01), select=True)
    front = link("in front", mesh("cube", "front", 0.8), (-1.6, 1.4, 0.4), select=True)
    front.show_in_front = True
    for i, kind in enumerate(("BOUNDS", "WIRE")):
        o = link(kind.lower(), mesh("monkey", kind), (-3.0 + i * 1.6, -2.2, 0.6), (0, 0, 0.4), (0.6, 0.6, 0.6))
        o.display_type = kind
    for i, kind in enumerate(("BOX", "SPHERE", "CYLINDER", "CONE", "CAPSULE")):
        o = link("bounds " + kind, mesh("sphere", kind, 0.9), (0.2 + i * 1.1, -2.3, 0.45), scale=(1, 0.8, 1.2))
        o.show_bounds, o.display_bounds_type = True, kind
    loose = bpy.data.meshes.new("loose")
    loose.from_pydata([(0, 0, 0), (0.6, 0, 0.5), (0, 0.6, 1.0), (0.8, 0.6, 0.2)], [(0, 1), (1, 2)], [])
    link("loose", loose, (3.6, 1.6, 0))
    named = link("axes and name", mesh("cube", "named", 0.5), (3.6, -0.9, 0.3), (0.2, 0.4, 0))
    named.show_axis, named.show_name = True, True
    bpy.context.view_layer.objects.active = active
    return {
        "outline": {"show_outline_selected": True},
        "outline_xray": {"show_outline_selected": True, "shading.show_xray": True},
        "origins": {"show_object_origins": True},
        "origins_all": {"show_object_origins": True, "show_object_origins_all": True},
        "extras": EXTRAS,
        "wireframes": {"show_wireframes": True},
        "wireframes_part": {"show_wireframes": True, "wireframe_threshold": 0.4, "wireframe_opacity": 0.5},
        "face_orientation": {"show_face_orientation": True},
        "text": {"show_text": True},
        "wire_mode": {"shading.type": "WIREFRAME"},
        "wire_mode_xray_off": {"shading.type": "WIREFRAME", "shading.show_xray_wireframe": False},
        "all": {
            **GRID, "show_cursor": True, "show_outline_selected": True, "show_object_origins": True,
            "show_relationship_lines": True, "show_extras": True, "show_text": True},
    }


def scene_empties():
    kinds = ["PLAIN_AXES", "ARROWS", "SINGLE_ARROW", "CIRCLE", "CUBE", "SPHERE", "CONE", "IMAGE"]
    image = bpy.data.images.new("picture", 32, 16)
    image.pixels = [v for i in range(32 * 16) for v in ((i % 32) / 31, (i // 32) / 15, 0.5, 0.4 + 0.6 * ((i // 4) % 2))]
    image.pack()
    for i, kind in enumerate(kinds):
        e = link(kind, None, (-2.6 + (i % 4) * 1.8, 1.2 - (i // 4) * 2.2, 0.5), (0.1 * i, 0.2, 0.3 * i), select=i in (1, 4))
        e.empty_display_type, e.empty_display_size = kind, 0.7
        if kind == "IMAGE":
            e.data = image
            e.empty_display_size = 1.6
    bpy.context.view_layer.objects.active = bpy.data.objects["CUBE"]
    child = link("child", None, (0.6, -2.4, 1.2))
    child.parent = bpy.data.objects["CIRCLE"]
    track = bpy.data.objects["CONE"].constraints.new("TRACK_TO")
    track.target = bpy.data.objects["ARROWS"]
    # Only its line: what constraints do to objects is for other tests.
    track.influence = 0.0
    for i, kind in enumerate(("FORCE", "WIND", "VORTEX", "TURBULENCE", "HARMONIC")):
        f = link("field " + kind, None, (-2.6 + i * 1.4, -3.2, 0.4), (0.3, 0, 0))
        bpy.context.view_layer.objects.active = f
        with bpy.context.temp_override(object=f, active_object=f):
            bpy.ops.object.forcefield_toggle()
        f.field.type = kind
        f.field.strength = 1.5 + i
        if i == 0:
            f.field.use_max_distance, f.field.distance_max = True, 0.9
    bpy.context.view_layer.objects.active = bpy.data.objects["CUBE"]
    return {"extras": EXTRAS, "relations": {"show_extras": True, "show_relationship_lines": True}}


def scene_lights():
    for i, (kind, shape) in enumerate(
        (("POINT", None), ("SUN", None), ("SPOT", None), ("AREA", "SQUARE"), ("AREA", "RECTANGLE"), ("AREA", "DISK"),
         ("AREA", "ELLIPSE"))
    ):
        light = bpy.data.lights.new(f"{kind} {shape}", kind)
        light.color = (1.0, 0.3 + 0.1 * i, 0.2)
        if kind == "AREA":
            light.shape, light.size, light.size_y = shape, 0.9, 0.5
        if kind == "SPOT":
            light.spot_size, light.spot_blend, light.show_cone = 0.9, 0.4, True
            light.shadow_soft_size = 0.2
        if kind == "POINT":
            light.shadow_soft_size = 0.4
        link(light.name, light, (-2.8 + (i % 4) * 1.8, 1.4 - (i // 4) * 2.4, 1.6), (0.3, 0.2 * i, 0), select=i in (0, 2))
    bpy.context.view_layer.objects.active = bpy.data.objects["SPOT None"]
    for i, kind in enumerate(("SPHERE", "PLANE", "VOLUME")):
        probe = bpy.data.lightprobes.new(kind, kind)
        if kind != "PLANE":
            probe.show_influence = True
        link("probe " + kind, probe, (-2.4 + i * 2.2, -2.8, 0.6), scale=(0.7, 0.7, 0.7), select=kind == "VOLUME")
    speaker = bpy.data.speakers.new("speaker")
    link("speaker", speaker, (3.4, -2.0, 0.6), (0.4, 0, 0.4), (0.6, 0.6, 0.6))
    return {"extras": EXTRAS, "light_colors": {**EXTRAS, "show_light_colors": True}}


def scene_cameras():
    for i, kind in enumerate(("PERSP", "ORTHO", "PANO")):
        cam = bpy.data.cameras.new(kind)
        cam.type = kind
        cam.ortho_scale, cam.display_size = 1.2, 0.8
        cam.show_limits, cam.show_mist, cam.show_sensor = i == 0, i == 0, i == 2
        cam.clip_end = 6
        cam.dof.use_dof, cam.dof.focus_distance = i == 0, 3.0
        link(kind, cam, (-2.4 + i * 2.2, 0.4, 1.2), (1.1, 0, 0.5 - i * 0.3), select=i == 1)
    scene = bpy.context.scene
    scene.camera = bpy.data.objects["PERSP"]
    scene.world = scene.world or bpy.data.worlds.new("World")
    scene.world.mist_settings.start, scene.world.mist_settings.depth = 1.0, 3.0
    link("cube", mesh("cube", "cube", 1.0), (-3.2, 2.8, 0.5))
    bpy.context.view_layer.objects.active = bpy.data.objects["ORTHO"]
    return {"extras": EXTRAS, "through_camera": {**EXTRAS, **GRID, "view": "CAMERA"}}


def scene_edited():
    """Settings of objects, lights and cameras before and after overlay_edits.py changed them."""
    for i, name in enumerate(("boxed", "wired", "in front", "colored", "round")):
        link(name, mesh("cube", name, 0.8), (-2.8 + i * 1.3, 1.8, 0.4 + 0.1 * i), (0.1, 0.2, 0.3))
    for i, name in enumerate(("empty", "field")):
        e = link(name, None, (-3.0 + i * 1.2, -0.2, 0.4), (0.2, 0.1, 0.4))
        e.empty_display_size = 0.4
    bpy.context.view_layer.objects.active = e
    with bpy.context.temp_override(object=e, active_object=e):
        bpy.ops.object.forcefield_toggle()
    for i, kind in enumerate(("POINT", "SPOT", "AREA")):
        light = bpy.data.lights.new(kind, kind)
        link(kind, light, (-0.4 + i * 1.5, -0.4, 1.2), (0.5, 0.3 * i, 0.2))
    cam = bpy.data.cameras.new("camera")
    cam.display_size = 0.5
    link("camera", cam, (-1.4, -3.0, 0.9), (1.2, 0, -0.4))
    scene = bpy.context.scene
    scene.camera = bpy.data.objects["camera"]
    scene.world = scene.world or bpy.data.worlds.new("World")
    probe = bpy.data.lightprobes.new("probe", "SPHERE")
    link("probe", probe, (1.6, -2.8, 0.6), scale=(0.5, 0.5, 0.5))
    lt = bpy.data.lattices.new("lattice")
    link("lattice", lt, (3.4, -2.0, 0.6), (0.1, 0.2, 0.5))
    view = {**EXTRAS, "shading.color_type": "OBJECT"}
    through = {**view, "view": "CAMERA"}
    return {"before": view, "before_through": through, "after": {"EDITS": "overlay_edits.py", **view}, "after_through": through}


def scene_drawn():
    """Images, a point cloud, curves and the scene's display settings before and after drawn_edits.py."""
    def picture(name, width, height, color):
        image = bpy.data.images.new(name, width, height, alpha=True)
        x, y = np.meshgrid(np.arange(width) / width, np.arange(height) / height)
        image.pixels.foreach_set(np.stack(color(x, y), -1).astype(np.float32).ravel())
        image.pack()
        return image

    checked = lambda x, y: ((x * 4).astype(int) + (y * 4).astype(int)) % 2
    one = np.ones_like
    ramp = picture("ramp", 32, 32, lambda x, y: (x, y, 0.4 * one(x), one(x)))
    picture("checks", 16, 16, lambda x, y: (checked(x, y), 0.3 * one(x), 1 - x, one(x)))
    clear = picture("see through", 16, 16, lambda x, y: (0.9 * one(x), 0.6 * one(x), y, 1.0 * checked(x, y)))
    for i, (name, image) in enumerate((("swapped", ramp), ("sampled", ramp), ("clear", clear))):
        data = bpy.data.meshes.new(name)
        data.from_pydata([(-0.7, 0, 0), (0.7, 0, 0), (0.7, 0, 1.4), (-0.7, 0, 1.4)], [], [(0, 1, 2, 3)])
        data.uv_layers.new(name="UVMap").data.foreach_set("uv", [-0.3, -0.3, 1.4, -0.3, 1.4, 1.4, -0.3, 1.4])
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        node = material.node_tree.nodes.new("ShaderNodeTexImage")
        node.image = image
        material.node_tree.nodes.active = node
        data.materials.append(material)
        link(name, data, (-2.8 + i * 1.7, 1.6, 0.1), (0, 0, 0.3))
    link("floor", mesh("cube", "floor", 3.0), (0, -0.6, -1.5), (0, 0, 0.1), (2.4, 2.0, 1.0))
    link("cube", mesh("cube", "cube", 0.8), (2.6, 1.0, 0.4), (0, 0, 0.5))
    e = link("picture", None, (-2.8, -1.4, 0.7), (1.2, 0, 0.4))
    e.empty_display_type, e.empty_display_size, e.data = "IMAGE", 1.5, ramp

    rng = np.random.default_rng(7)
    points = bpy.data.pointclouds.new("points")
    points.resize(40)
    points.attributes["position"].data.foreach_set("vector", (rng.random(120) * 1.6).astype(np.float32))
    radius = points.attributes.get("radius") or points.attributes.new("radius", "FLOAT", "POINT")
    radius.data.foreach_set("value", (0.05 + rng.random(40) * 0.08).astype(np.float32))
    link("points", points, (-1.6, -2.2, 0.1))
    curves = bpy.data.hair_curves.new("curves")
    curves.add_curves([6] * 12)
    at = np.array([(c % 4 * 0.4 + 0.05 * i * i, c // 4 * 0.4, 0.3 * i) for c in range(12) for i in range(6)], np.float32)
    curves.attributes["position"].data.foreach_set("vector", at.ravel())
    radius = curves.attributes.get("radius") or curves.attributes.new("radius", "FLOAT", "POINT")
    radius.data.foreach_set("value", np.full(72, 0.03, np.float32))
    link("curves", curves, (0.9, -1.8, 0.0))

    cam = bpy.data.cameras.new("camera")
    link("camera", cam, (0.4, -9.0, 4.0), (1.2, 0, 0.0))
    cam.show_background_images = True
    background = cam.background_images.new()
    background.image, background.alpha, background.scale = bpy.data.images["checks"], 0.5, 0.6
    background.display_depth = "FRONT"
    scene = bpy.context.scene
    scene.camera = bpy.data.objects["camera"]
    scene.render.hair_type = "STRIP"
    view = {
        **EXTRAS, "shading.color_type": "TEXTURE", "shading.show_shadows": True, "shading.show_cavity": True,
        "shading.cavity_type": "WORLD"}
    through = {**view, "view": "CAMERA"}
    return {"before": view, "before_through": through, "after": {"EDITS": "drawn_edits.py", **view}, "after_through": through}


def scene_switches():
    """One scene with each of view_switches.py's settings."""
    scene_objects()
    data = bpy.data.objects["selected"].data
    colors = data.color_attributes.new("colors", "BYTE_COLOR", "CORNER")
    for i, c in enumerate(colors.data):
        c.color = (i % 3 * 0.4, i % 5 * 0.2, 0.5, 1)
    data.color_attributes.active_color = colors
    bpy.data.objects["beside"].color = (0.1, 0.7, 0.9, 1)
    # The theme has no colour for faces seen from their front.
    bpy.data.objects["beside"].data.flip_normals()
    return {name: {"SWITCH": n} for n, (name, _) in enumerate(switches()["SWITCHES"])}


def switches():
    found = {}
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "view_switches.py")) as f:
        exec(compile(f.read(), "view_switches.py", "exec"), found)
    return found


def scene_edit():
    """A mesh in edit mode: some of it selected, marked, hidden or without faces."""
    import bmesh

    data = bpy.data.meshes.new("edited")
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=12, v_segments=7, radius=1.6)
    for v in bm.verts:
        v.co.x *= 1.5
    loose = [bm.verts.new(co) for co in ((2.8, -1.2, 0.2), (3.4, -0.6, 1.0), (3.6, -1.6, 0.4))]
    bm.edges.new(loose[:2])
    bm.to_mesh(data)
    bm.free()
    data.shade_smooth()
    obj = link("edited", data, (0, 0, 0.6), (0.1, 0, 0.4), select=True)
    link("beside", mesh("cube", "beside", 1.0), (-3.0, -1.0, 0.5))
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode="EDIT")
    bm = bmesh.from_edit_mesh(data)
    bm.verts.ensure_lookup_table(), bm.edges.ensure_lookup_table(), bm.faces.ensure_lookup_table()
    edge_crease = bm.edges.layers.float.new("crease_edge")
    edge_bevel = bm.edges.layers.float.new("bevel_weight_edge")
    vert_crease = bm.verts.layers.float.new("crease_vert")
    for i, e in enumerate(bm.edges):
        e.seam, e.smooth = i % 11 == 0, i % 13 != 0
        e[edge_crease] = 0.7 if i % 17 == 0 else 0.0
        e[edge_bevel] = 0.5 if i % 19 == 0 else 0.0
    for i, v in enumerate(bm.verts):
        v[vert_crease] = 0.8 if i % 9 == 0 else 0.0
    for f in bm.faces[40:44]:
        f.hide_set(True)
    bmesh.update_edit_mesh(data)
    marks = {
        "show_faces": True, "show_edge_seams": True, "show_edge_sharp": True, "show_edge_crease": True,
        "show_edge_bevel_weight": True,
    }
    return {
        "vert": {**marks, "SELECT": "VERT"},
        "edge": {**marks, "SELECT": "EDGE"},
        "face": {**marks, "SELECT": "FACE"},
        "face_dots": {**marks, "SELECT": "FACE", "show_face_center": True},
        "plain": {"SELECT": "VERT"},
        "normals": {
            "SELECT": "VERT", "show_face_normals": True, "show_vertex_normals": True, "show_split_normals": True,
            "normals_length": 0.3},
        "normals_screen": {"SELECT": "VERT", "show_vertex_normals": True, "use_normals_constant_screen_size": True},
        "retopology": {**marks, "SELECT": "FACE", "show_retopology": True},
        "xray": {**marks, "SELECT": "VERT", "shading.show_xray": True},
        "wire": {**marks, "SELECT": "FACE", "shading.type": "WIREFRAME"},
    }


def scene_backgrounds():
    """A camera with pictures behind and in front of what it sees."""
    link("cube", mesh("cube", "cube", 1.6), (0.2, 0, 0.6), (0, 0, 0.5))
    cam = bpy.data.cameras.new("camera")
    link("camera", cam, (2.2, -6.0, 2.6), (1.2, 0, 0.35))
    bpy.context.scene.camera = bpy.data.objects["camera"]
    cam.show_background_images = True
    for i, (w, h) in enumerate(((64, 32), (24, 40))):
        image = bpy.data.images.new(f"picture{i}", w, h, alpha=True)
        x, y = np.meshgrid(np.arange(w), np.arange(h))
        checks = ((x // 8 + y // 8) % 2).astype(np.float32)
        rgba = np.stack([x / w, y / h, checks, np.where(x > 4, 1.0, 0.4)], -1).astype(np.float32)
        image.pixels.foreach_set(rgba.ravel())
        image.pack()
        bg = cam.background_images.new()
        bg.image, bg.display_depth, bg.alpha = image, ("BACK", "FRONT")[i], (0.8, 0.5)[i]
        bg.frame_method = ("FIT", "CROP")[i]
        bg.scale, bg.rotation, bg.offset = (1.0, 0.4)[i], (0.0, 0.3)[i], ((0.0, 0.0), (0.2, -0.15))[i]
        bg.use_flip_x = i == 1
    return {"pictures": {"view": "CAMERA"}, "with_extras": {**EXTRAS, "view": "CAMERA"}}


def scene_lattice():
    """A lattice in edit mode with weights, and one beside it that shows only its outside."""
    def lattice(name, size, outside, loc, select=False):
        lt = bpy.data.lattices.new(name)
        lt.points_u, lt.points_v, lt.points_w = size
        lt.use_outside = outside
        return link(name, lt, loc, (0.1, 0.2, 0.3), (1.8, 1.8, 1.8), select=select)

    ob = lattice("edited", (3, 4, 3), False, (-1.6, 0, 0.8), select=True)
    lattice("outside", (4, 4, 4), True, (1.6, 0.6, 0.8))
    for i, weight in enumerate((0.9, 0.4)):
        ob.vertex_groups.new(name=f"group{i}").add(list(range(i * 6, 24 + i * 6)), weight, "REPLACE")
    ob.vertex_groups.active_index = 1
    for i, p in enumerate(ob.data.points):
        p.select = i % 3 == 0
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    return {"edit": EXTRAS, "no_extras": {}}


def scene_pointcloud():
    """The points of a point cloud in edit mode."""
    data = bpy.data.pointclouds.new("points")
    data.resize(60)
    rng = np.random.default_rng(4)
    data.attributes["position"].data.foreach_set("vector", (rng.random(180) * 3.0 - 1.5).astype(np.float32))
    radius = data.attributes.get("radius") or data.attributes.new("radius", "FLOAT", "POINT")
    radius.data.foreach_set("value", (0.05 + rng.random(60) * 0.15).astype(np.float32))
    chosen = data.attributes.new(".selection", "BOOLEAN", "POINT")
    chosen.data.foreach_set("value", np.arange(60) % 3 == 0)
    ob = link("points", data, (0, 0, 0.9), (0.2, 0.1, 0.4), select=True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    return {"edit": EXTRAS}


def scene_weights():
    """Meshes in edit mode: one with weights and a modifier that is not on the cage, and a skin."""
    ob = link("weighted", mesh("sphere", "weighted", 2.2), (-1.4, 0, 0.8), select=True)
    for i in range(2):
        ob.vertex_groups.new(name=f"group{i}")
    for v in ob.data.vertices:
        if v.co.z > -0.6:
            ob.vertex_groups[1].add([v.index], max(0.0, min(1.0, v.co.x * 0.5 + 0.5)), "REPLACE")
    ob.vertex_groups.active_index = 1
    # It changes no vertex, but the mesh is not the edited one any more.
    ob.modifiers.new("uvs", "UV_WARP").show_in_editmode = True
    data = bpy.data.meshes.new("skinned")
    data.from_pydata([(0, 0, 0), (0, 0, 1.2), (0.8, 0, 1.8)], [(0, 1), (1, 2)], [])
    other = link("skinned", data, (1.8, 0, 0.2), select=True)
    other.modifiers.new("skin", "SKIN").show_viewport = False
    for v, r in zip(data.skin_vertices[0].data, (0.4, 0.25, 0.3)):
        v.radius = (r, r * 0.8)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    return {
        "shown": {"SELECT": "VERT", "show_faces": True, "show_weight": True, "weight_paint_mode_opacity": 1.0},
        "half": {"SELECT": "VERT", "show_weight": True, "weight_paint_mode_opacity": 0.5},
        "cage": {"SELECT": "FACE", "show_faces": True, "show_weight": False},
    }


def select(kind):
    """Selects some of the mesh being edited, the last of it active."""
    import bmesh

    bpy.context.scene.tool_settings.mesh_select_mode = tuple(kind == k for k in ("VERT", "EDGE", "FACE"))
    data = bpy.context.view_layer.objects.active.data
    bm = bmesh.from_edit_mesh(data)
    items = {"VERT": bm.verts, "EDGE": bm.edges, "FACE": bm.faces}[kind]
    for group in (bm.verts, bm.edges, bm.faces):
        for item in group:
            item.select_set(False)
    bm.select_history.clear()
    items.ensure_lookup_table()
    for item in list(items)[12:30]:
        if not item.hide:
            item.select_set(True)
            last = item
    bm.select_history.add(last)
    if kind == "FACE":
        bm.faces.active = last
    bm.select_flush_mode()
    bmesh.update_edit_mesh(data)


def scene_bones():
    """An armature of a chain and some single bones, posed, with shapes, limits and constraints."""
    arm = bpy.data.armatures.new("rig")
    rig = link("rig", arm, (0, 0, 0.3), (0, 0, 0.3), (1.1, 1.1, 1.1), select=True)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    joints = [(-2.4, 0, 0), (-2.2, 0, 1.2), (-1.4, 0.2, 1.9), (-0.5, 0.1, 1.6), (0.1, -0.1, 0.9)]
    parent = None
    for i, (a, b) in enumerate(zip(joints, joints[1:])):
        bone = arm.edit_bones.new(f"chain{i}")
        bone.head, bone.tail, bone.parent, bone.use_connect = a, b, parent, parent is not None
        bone.roll, bone.head_radius, bone.tail_radius = 0.3 * i, 0.12, 0.08 + 0.02 * i
        bone.envelope_distance, bone.bbone_x, bone.bbone_z = 0.15, 0.08, 0.05
        parent = bone
    for i, (x, y) in enumerate(((1.0, -0.8), (1.9, -0.6), (2.8, -0.4), (3.4, 0.6))):
        bone = arm.edit_bones.new(f"single{i}")
        bone.head, bone.tail, bone.roll = (x, y, 0), (x + 0.2, y, 0.9), 0.5 * i
        bone.parent = arm.edit_bones["chain0"] if i == 0 else None
        bone.head_radius, bone.tail_radius, bone.envelope_distance = 0.1, 0.14, 0.1
        bone.bbone_x = bone.bbone_z = 0.07
    target = arm.edit_bones.new("target")
    target.head, target.tail = (0.6, 0.6, 1.4), (0.6, 0.6, 1.8)
    bpy.ops.object.mode_set(mode="POSE")
    bones = rig.pose.bones
    bones["chain1"].rotation_mode = "XYZ"
    bones["chain1"].rotation_euler = (0.2, 0.3, 0.1)
    bones["single1"].location = (0, 0.1, 0.2)
    ik = bones["chain3"].constraints.new("IK")
    ik.target, ik.subtarget, ik.chain_count = rig, "target", 3
    bones["single2"].constraints.new("LIMIT_LOCATION")
    limited = bones["single0"]
    limited.use_ik_limit_x = limited.use_ik_limit_z = True
    limited.ik_min_x, limited.ik_max_x, limited.ik_min_z, limited.ik_max_z = -0.6, 0.9, -0.4, 1.2
    for name, shape in (("single1", "cube"), ("single2", "sphere"), ("single3", None)):
        if shape:
            o = link("shape " + shape, mesh(shape, "shape " + shape, 0.5))
            o.hide_set(True)
        else:
            o = link("shape empty", None)
            o.empty_display_type = "CIRCLE"
            o.hide_set(True)
        bones[name].custom_shape = o
        bones[name].custom_shape_wire_width = 2.0
    for name in ("chain3", "single0"):
        bones[name].select = True
    arm.bones.active = arm.bones["single0"]
    arm.bones["chain1"].color.palette = "THEME03"
    kinds = {"octa": "OCTAHEDRAL", "stick": "STICK", "bbone": "BBONE", "envelope": "ENVELOPE", "wire": "WIRE"}
    lines = {"show_bones": True, "show_relationship_lines": True, "show_outline_selected": True}
    modes = {}
    for name, kind in kinds.items():
        modes[name] = {**lines, "RIG": ("POSE", kind)}
        modes["object_" + name] = {**lines, "RIG": ("OBJECT", kind)}
        modes["edit_" + name] = {**lines, "RIG": ("EDIT", kind)}
    modes["shapes"] = {**lines, "RIG": ("POSE", "OCTAHEDRAL", "shapes", "axes", "colors")}
    modes["object_shapes"] = {**lines, "RIG": ("OBJECT", "OCTAHEDRAL", "shapes")}
    modes["xray"] = {**lines, "RIG": ("POSE", "OCTAHEDRAL", "shapes"), "shading.show_xray": True}
    modes["wire_mode"] = {**lines, "RIG": ("POSE", "OCTAHEDRAL"), "shading.type": "WIREFRAME"}
    return modes


def set_rig(mode, kind, *shown):
    rig = bpy.data.objects["rig"]
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode=mode)
    rig.data.display_type = kind
    rig.data.show_bone_custom_shapes = "shapes" in shown
    rig.data.show_axes = "axes" in shown
    rig.data.show_bone_colors = "colors" in shown
    bpy.context.view_layer.update()


SCENES = {
    "grid": scene_grid, "objects": scene_objects, "empties": scene_empties, "lights": scene_lights,
    "backgrounds": scene_backgrounds, "lattice": scene_lattice, "pointcloud": scene_pointcloud,
    "weights": scene_weights, "cameras": scene_cameras, "edited": scene_edited, "drawn": scene_drawn, "switches": scene_switches,
    "edit": scene_edit, "bones": scene_bones,
}


def write_png(path, rgba):
    height, width, _ = rgba.shape
    px = np.clip(np.floor(rgba * 255 + 0.5), 0, 255).astype(np.uint8)
    raw = b"".join(b"\0" + px[y].tobytes() for y in range(height))
    chunk = lambda tag, data: struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", width, height, 8, 6, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def set_region_size(region, width):
    """Gives a region the width it would have in a window of this size (`ARegion.sizex`).

    The window's layout does that, which background mode never makes; without it the grid of views
    along an axis has no spacing and is not drawn.
    """
    # Offsets in the ARegion of Blender 5.3 (its SDNA).
    winx, sizex = (ctypes.c_short.from_address(region.as_pointer() + offset) for offset in (184, 198))
    if bpy.app.version[:2] != (5, 3) or winx.value != region.width:
        raise RuntimeError("ARegion is not laid out as in Blender 5.3")
    sizex.value = width


def view_setup(context, kind, width, height):
    """Points the view; gives its matrix and the window matrix the original makes for this size."""
    space = context["space_data"]
    r3d = space.region_3d
    space.lens, space.clip_start, space.clip_end = 50, 0.1, 100
    if kind in ("TOP", "FRONT"):
        # Only the operator marks a view as one along an axis, which the grid asks for.
        with bpy.context.temp_override(**context):
            bpy.ops.view3d.view_axis(type=kind)
    else:
        r3d.view_rotation = Euler((math.radians(62), 0, math.radians(28))).to_quaternion()
    r3d.view_perspective = "PERSP" if kind == "PERSP" else "ORTHO"
    r3d.view_location, r3d.view_distance = Vector((0, -0.4, 0.4)), 12.0
    r3d.update()
    if kind == "CAMERA":
        r3d.view_perspective = "CAMERA"
        r3d.update()
        camera = bpy.context.scene.camera
        depsgraph = bpy.context.evaluated_depsgraph_get()
        return camera.matrix_world.inverted(), camera.calc_matrix_camera(depsgraph, x=width, y=height)
    near, far = space.clip_start, space.clip_end
    if kind == "PERSP":
        x = near * 36.0 / space.lens
        y = x * height / width
        depth = far - near
        win = ((near / x, 0, 0, 0), (0, near / y, 0, 0), (0, 0, -(far + near) / depth, -2 * far * near / depth), (0, 0, -1, 0))
    else:
        x = r3d.view_distance * 36.0 / space.lens
        y = x * height / width
        win = ((1 / x, 0, 0, 0), (0, 1 / y, 0, 0), (0, 0, -1 / (far / 2), 0), (0, 0, 0, 1))
    return r3d.view_matrix.copy(), Matrix(win)


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :]
    as_png = "--png" in argv
    argv = [a for a in argv if not a.startswith("--")]
    out, width, height = argv[0], int(argv[1]), int(argv[2])
    wanted = argv[3].split(",") if len(argv) > 3 else None
    os.makedirs(out, exist_ok=True)
    gpu.init()
    for name, make in SCENES.items():
        if wanted and not any(w.split("/")[0] == name for w in wanted):
            continue
        bpy.ops.wm.read_factory_settings()
        for o in list(bpy.data.objects):
            bpy.data.objects.remove(o)
        scene = bpy.context.scene
        scene.view_settings.view_transform = "Standard"
        modes = make()
        layer = bpy.context.view_layer
        layer.update()
        window = bpy.context.window_manager.windows[0]
        area = next(a for a in window.screen.areas if a.type == "VIEW_3D")
        region = next(r for r in area.regions if r.type == "WINDOW")
        space = area.spaces.active
        context = dict(window=window, screen=window.screen, area=area, region=region, space_data=space)
        set_region_size(region, width)
        scene.cursor.location = (1.2, -1.0, 0.8)
        # Views along an axis at once, not turned to over some frames.
        bpy.context.preferences.view.smooth_view = 0
        for mode, settings in modes.items():
            full = f"{name}/{mode}"
            if wanted and name not in wanted and full not in wanted:
                continue
            shading, overlay = space.shading, space.overlay
            shading.type, shading.show_xray, shading.show_xray_wireframe = "SOLID", False, True
            shading.background_type, shading.background_color = "THEME", (0.2, 0.25, 0.3)
            for k, v in OFF.items():
                setattr(overlay, k, v)
            for k, v in settings.items():
                if k.startswith("shading."):
                    setattr(shading, k[8:], v)
                elif k == "SELECT":
                    select(v)
                elif k == "EDITS":
                    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), v)) as f:
                        exec(compile(f.read(), v, "exec"), {})
                    layer.update()
                elif k == "SWITCH":
                    switches()["apply"](v)
                elif k == "RIG":
                    set_rig(*v)
                elif k != "view":
                    setattr(overlay, k, v)
            view, win = view_setup(context, settings.get("view", "PERSP"), width, height)
            offscreen = gpu.types.GPUOffScreen(width, height, format="RGBA16F")
            offscreen.draw_view3d(scene, layer, space, region, view, win, do_color_management=True)
            with offscreen.bind():
                data = gpu.state.active_framebuffer_get().read_color(0, 0, width, height, 4, 0, "FLOAT")
            data.dimensions = width * height * 4
            pixels = np.array(data, np.float32).reshape(height, width, 4)[::-1]
            offscreen.free()
            path = os.path.join(out, f"{name}.{mode}")
            if as_png:
                write_png(path + ".png", pixels)
            else:
                pixels.tofile(path + ".f32")
            bpy.ops.wm.save_as_mainfile(filepath=path + ".blend", copy=True, compress=True)
            print("OVREF", full, pixels[0, 0])


main()
