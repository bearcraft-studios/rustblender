# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What Blender's modifiers make of some test meshes, as the oracle for `crates/modifiers`.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python modifiers_reference.py -- all OUT.json.gz [TYPES]
    blender -b --factory-startup --python-exit-code 1 --python modifiers_reference.py -- some OUT.json.gz
    blender -b --factory-startup --python-exit-code 1 --python modifiers_reference.py -- times OUT.json [VERTS...]
    blender -b --factory-startup --python-exit-code 1 --python modifiers_reference.py -- rig OUT_rig.blend

`all`: {"meshes": {name: mesh}, "objects": {number: {"mat": 16 numbers, "mesh": name}}, "cases": [case, ...]},
the meshes as in `bmesh_reference.py`. A case is {"op": the modifier's type, "in": mesh, "args": what was set,
"md": [[type, the settings as they are in memory], ...], "ctime": frame, "mesh": the result, "errors": the message
at each modifier}, and with "before" the settings at the frame that was evaluated before this one. In the settings
pointers to objects are the object's number, all others are zero. `some`: every third case without the
largest and without those of `needs_patches`, which is what the repository has. The original works on several
threads: the last digit of a few places (up to 1e-6) is another one at each run. `times`: seconds the dependency graph needs for each modifier on a
grid.
"""

import ctypes
import gzip
import json
import math
import os
import re
import struct
import sys
import time

import bmesh
import bpy
from mathutils import Matrix

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import bmesh_reference as ref  # noqa: E402

GROUPS = ["Group", "Side.L", "Side.R"]


def layouts():
    """For each DNA struct its size and where its pointers are."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "dna", "src", "generated.rs")
    text = open(path, encoding="utf-8").read()
    out = {}
    for m in re.finditer(r"pub struct (\w*ModifierData) \{(.*?)\n\}", text, re.S):
        name = m.group(1)
        pointers = re.findall(r"pub (\w+): Ptr,", m.group(2))
        arrays = re.findall(r"pub (\w+): \[Ptr; (\d+)\],", m.group(2))
        size = int(re.search(r"size_of::<%s>\(\) == (\d+)" % name, text).group(1))
        at = lambda f: int(re.search(r"offset_of!\(%s, %s\) == (\d+)" % (name, f), text).group(1))
        out[name] = (size, [at(f) for f in pointers] + [at(f) + 8 * k for f, n in arrays for k in range(int(n))])
    return out


LAYOUTS = layouts()

# Types of modifiers to time, all if empty.
ONLY = set(filter(None, os.environ.get("MOD_TYPES", "").split(",")))

# The struct of each type of modifier.
STRUCTS = {
    "MIRROR": "MirrorModifierData",
    "DECIMATE": "DecimateModifierData",
    "WAVE": "WaveModifierData",
    "HOOK": "HookModifierData",
    "ARRAY": "ArrayModifierData",
    "EDGE_SPLIT": "EdgeSplitModifierData",
    "DISPLACE": "DisplaceModifierData",
    "SMOOTH": "SmoothModifierData",
    "CAST": "CastModifierData",
    "BEVEL": "BevelModifierData",
    "SIMPLE_DEFORM": "SimpleDeformModifierData",
    "WARP": "WarpModifierData",
    "TRIANGULATE": "TriangulateModifierData",
    "WIREFRAME": "WireframeModifierData",
    "WELD": "WeldModifierData",
    "MASK": "MaskModifierData",
    "BUILD": "BuildModifierData",
    "SOLIDIFY": "SolidifyModifierData",
    "SCREW": "ScrewModifierData",
    "LAPLACIANSMOOTH": "LaplacianSmoothModifierData",
    "CORRECTIVE_SMOOTH": "CorrectiveSmoothModifierData",
    "LAPLACIANDEFORM": "LaplacianDeformModifierData",
    "SURFACE_DEFORM": "SurfaceDeformModifierData",
    "MESH_DEFORM": "MeshDeformModifierData",
    "SUBSURF": "SubsurfModifierData",
    "UV_PROJECT": "UVProjectModifierData",
    "UV_WARP": "UVWarpModifierData",
    "LATTICE": "LatticeModifierData",
    "BOOLEAN": "BooleanModifierData",
    "ARMATURE": "ArmatureModifierData",
}


# Those bound to the mesh of another object, and the setting that has it.
BOUND_TO = {"SURFACE_DEFORM": "target", "MESH_DEFORM": "object"}


def settings(md, numbers):
    """The settings as they are in memory."""
    size, pointers = LAYOUTS[STRUCTS[md.type]]
    data = bytearray(ctypes.string_at(md.as_pointer(), size))
    header, header_pointers = LAYOUTS["ModifierData"]
    for at in header_pointers:
        data[at : at + 8] = bytes(8)
    for at in pointers:
        number = numbers.get(int.from_bytes(data[at : at + 8], "little"), 0)
        data[at : at + 8] = number.to_bytes(8, "little")
    if md.type == "CORRECTIVE_SMOOTH":
        # `delta_cache` is runtime only (the last 32 bytes).
        data[size - 32 : size] = bytes(32)
    # The time it took and its number are never the same.
    data[24:28] = bytes(4)
    data[40:44] = bytes(4)
    return [int.from_bytes(data[16:20], "little"), data.hex()]


def settings_of(md, props):
    for name, value in props.items():
        if name == "projectors":
            md.projector_count = len(value)
            for i, ob in enumerate(value):
                md.projectors[i].object = ob
            continue
        if name.endswith(tuple("012")) and name[:-1] in ("use_axis", "use_bisect_axis", "use_bisect_flip_axis"):
            getattr(md, name[:-1])[int(name[-1])] = value
        else:
            setattr(md, name, value)


def error_of(md):
    """`ModifierData.error`, at 104: what the user reads at the modifier."""
    ptr = int.from_bytes(ctypes.string_at(md.as_pointer() + 104, 8), "little")
    return ctypes.string_at(ptr).decode() if ptr else None


def cases():
    """(modifier, settings, meshes)"""
    few = ["cube", "sheet", "ngons", "torus"]
    many = [*few, "ico", "odd", "holed", "tube", "doubled", "monkey", "empty"]
    x, y, z = ({"use_axis0": i == 0, "use_axis1": i == 1, "use_axis2": i == 2} for i in range(3))
    yield "MIRROR", {}, many
    yield "MIRROR", {"use_mirror_merge": False, **y}, few
    yield "MIRROR", {**x, "use_axis2": True, "merge_threshold": 0.3}, many
    yield "MIRROR", {"use_bisect_axis0": True}, many
    yield "MIRROR", {**z, "use_bisect_axis2": True, "use_bisect_flip_axis2": True, "bisect_threshold": 0.1}, many
    yield "MIRROR", {"mirror_object": 1, "use_bisect_axis0": True}, few
    yield "MIRROR", {"mirror_object": 2, **y}, few
    yield "MIRROR", {"use_mirror_u": True, "use_mirror_v": True, "mirror_offset_u": 0.25, "offset_u": 0.5}, few
    yield "MIRROR", {"use_mirror_u": True, "use_mirror_udim": True, "use_mirror_vertex_groups": False}, few
    for mode in ("ALL", "CONNECTED"):
        yield "WELD", {"mode": mode}, many
        yield "WELD", {"mode": mode, "merge_threshold": 0.7}, many
        yield "WELD", {"mode": mode, "merge_threshold": 1.2, "vertex_group": "Group"}, few
        yield "WELD", {"mode": mode, "merge_threshold": 1.1, "vertex_group": "Group", "invert_vertex_group": True}, few
    yield "WELD", {"mode": "CONNECTED", "merge_threshold": 3.0, "loose_edges": True}, ["odd", "holed", "rings"]
    for quad in ("BEAUTY", "FIXED", "FIXED_ALTERNATE", "SHORTEST_DIAGONAL", "LONGEST_DIAGONAL"):
        yield "TRIANGULATE", {"quad_method": quad}, many
    yield "TRIANGULATE", {"ngon_method": "CLIP", "min_vertices": 5}, many
    yield "EDGE_SPLIT", {}, many
    yield "EDGE_SPLIT", {"use_edge_angle": False}, many
    yield "EDGE_SPLIT", {"use_edge_sharp": False, "split_angle": 0.0}, many
    yield "EDGE_SPLIT", {"use_edge_sharp": False, "split_angle": 1.2}, many
    yield "WIREFRAME", {}, many
    yield "WIREFRAME", {"thickness": 0.2, "offset": 0.5, "use_boundary": True, "use_replace": False}, many
    yield "WIREFRAME", {"use_crease": True, "crease_weight": 0.7, "use_relative_offset": True, "use_boundary": True}, few
    yield "WIREFRAME", {"vertex_group": "Group", "thickness_vertex_group": 0.2, "material_offset": 1}, few
    yield "WIREFRAME", {"use_even_offset": False, "vertex_group": "Side.L", "invert_vertex_group": True}, few
    yield "DECIMATE", {"decimate_type": "UNSUBDIV", "iterations": 2}, many
    yield "DECIMATE", {"decimate_type": "UNSUBDIV", "iterations": 1}, many
    yield "DECIMATE", {"decimate_type": "DISSOLVE", "angle_limit": 0.3}, many
    yield "DECIMATE", {"decimate_type": "DISSOLVE", "angle_limit": 0.6, "use_dissolve_boundaries": True}, many
    yield "DECIMATE", {"decimate_type": "DISSOLVE", "angle_limit": 0.6, "delimit": {"SEAM", "UV", "MATERIAL"}}, many
    for ratio in (0.7, 0.2):
        yield "DECIMATE", {"ratio": ratio}, many
        yield "DECIMATE", {"ratio": ratio, "use_collapse_triangulate": True}, many
        yield "DECIMATE", {"ratio": ratio, "vertex_group": "Group", "vertex_group_factor": 0.8}, few
        yield "DECIMATE", {"ratio": ratio, "use_symmetry": True, "symmetry_axis": "X"}, many
    yield "BEVEL", {}, many
    yield "BEVEL", {"segments": 3, "limit_method": "NONE"}, many
    yield "BEVEL", {"affect": "VERTICES", "segments": 2, "width": 0.2}, many
    yield "BEVEL", {"limit_method": "WEIGHT", "width": 0.3, "segments": 2}, few
    yield "BEVEL", {"limit_method": "WEIGHT", "affect": "VERTICES", "vertex_weight": "weight", "width": 0.3}, few
    yield "BEVEL", {"limit_method": "VGROUP", "vertex_group": "Group", "width": 0.2, "material": 1}, few
    yield "BEVEL", {"limit_method": "NONE", "offset_type": "PERCENT", "width_pct": 20.0, "mark_sharp": True}, few
    yield "BEVEL", {"limit_method": "NONE", "miter_outer": "MITER_ARC", "miter_inner": "MITER_ARC", "spread": 0.15}, few
    yield "BEVEL", {"limit_method": "NONE", "use_clamp_overlap": False, "loop_slide": False, "width": 0.4}, few
    yield "BEVEL", {"limit_method": "NONE", "face_strength_mode": "FSTR_ALL", "vmesh_method": "CUTOFF", "segments": 2}, few
    yield "ARRAY", {}, many
    yield "ARRAY", {"count": 4, "use_merge_vertices": True, "merge_threshold": 0.05}, many
    yield "ARRAY", {"count": 3, "use_merge_vertices": True, "use_merge_vertices_cap": True, "use_object_offset": True,
                    "use_relative_offset": False, "offset_object": 1, "merge_threshold": 0.8}, few
    yield "ARRAY", {"fit_type": "FIT_LENGTH", "fit_length": 9.0, "use_constant_offset": True,
                    "constant_offset_displace": (0.5, 0.25, 0.0)}, few
    yield "ARRAY", {"start_cap": 2, "end_cap": 2, "offset_u": 0.1, "offset_v": 0.2}, few
    yield "ARRAY", {"start_cap": 2, "end_cap": 3, "use_merge_vertices": True, "merge_threshold": 0.5}, few
    for kind in ("SPHERE", "CYLINDER", "CUBOID"):
        yield "CAST", {"cast_type": kind}, many
        yield "CAST", {"cast_type": kind, "factor": 1.2, "size": 1.5, "use_z": False}, few
        yield "CAST", {"cast_type": kind, "object": 1, "radius": 2.0, "vertex_group": "Group"}, few
        yield "CAST", {"cast_type": kind, "object": 1, "use_transform": True, "use_radius_as_size": True, "radius": 2.5}, few
    yield "SMOOTH", {}, many
    yield "SMOOTH", {"factor": 0.8, "iterations": 5, "use_y": False}, many
    yield "SMOOTH", {"factor": 1.3, "iterations": 2, "vertex_group": "Group", "invert_vertex_group": True}, few
    for direction in ("X", "Y", "Z", "NORMAL", "CUSTOM_NORMAL", "RGB_TO_XYZ"):
        yield "DISPLACE", {"direction": direction, "strength": 0.4}, many
    yield "DISPLACE", {"direction": "Y", "space": "GLOBAL", "mid_level": 0.2}, few
    yield "DISPLACE", {"vertex_group": "Group", "strength": 0.3}, few
    yield "DISPLACE", {"vertex_group": "Side.R", "invert_vertex_group": True, "strength": -0.3}, few
    for method in ("TWIST", "BEND", "TAPER", "STRETCH"):
        prop = {"angle": 1.1} if method in ("TWIST", "BEND") else {"factor": 0.6}
        for axis in "XYZ":
            yield "SIMPLE_DEFORM", {"deform_method": method, "deform_axis": axis, **prop}, few
        yield "SIMPLE_DEFORM", {"deform_method": method, "origin": 1, "limits": (0.2, 0.7), "vertex_group": "Group", **prop}, few
        yield "SIMPLE_DEFORM", {"deform_method": method, "deform_axis": "Z", "lock_x": True, **prop}, few
    for falloff in ("NONE", "SHARP", "SMOOTH", "ROOT", "LINEAR", "CONSTANT", "SPHERE", "INVERSE_SQUARE"):
        yield "WARP", {"object_from": 1, "object_to": 2, "falloff_type": falloff, "falloff_radius": 3.0}, few
    yield "WARP", {"object_from": 1, "object_to": 2, "strength": -0.6, "use_volume_preserve": True, "falloff_type": "NONE"}, few
    yield "WARP", {"object_from": 2, "object_to": 3, "vertex_group": "Group", "strength": 0.6, "falloff_type": "NONE"}, few
    yield "WAVE", {"width": 2.0, "time_offset": -3.0}, many
    yield "WAVE", {"use_y": False, "use_normal": True, "height": 0.3, "falloff_radius": 4.0}, many
    yield "WAVE", {"use_x": False, "use_cyclic": False, "start_position_object": 1, "vertex_group": "Group"}, few
    yield "WAVE", {"lifetime": 5.0, "damping_time": 20.0, "time_offset": -8.0, "width": 5.0}, few
    for falloff in ("NONE", "SHARP", "SMOOTH", "ROOT", "LINEAR", "CONSTANT", "SPHERE", "INVERSE_SQUARE"):
        yield "HOOK", {"object": 1, "vertex_group": "Group", "falloff_type": falloff, "falloff_radius": 3.0,
                       "center": (0.5, 0.5, 0.0), "strength": 0.8}, few
    yield "HOOK", {"object": 2, "vertex_group": "Side.L", "use_falloff_uniform": True, "falloff_radius": 2.0}, few
    yield "HOOK", {"object": 2, "matrix_inverse": Matrix.Scale(0.5, 4), "vertex_group": "Side.L"}, few
    yield "SOLIDIFY", {"thickness": 0.1}, many
    yield "SOLIDIFY", {"thickness": 0.2, "offset": 0.4, "use_even_offset": True, "use_quality_normals": True}, many
    yield "SOLIDIFY", {"thickness": 0.3, "use_rim": False, "use_flip_normals": True, "material_offset": 1}, few
    yield "SOLIDIFY", {"thickness": -0.2, "use_rim_only": True, "material_offset_rim": 2, "edge_crease_rim": 0.5}, many
    yield "SOLIDIFY", {"thickness": 0.2, "edge_crease_inner": 0.4, "edge_crease_outer": 0.6, "vertex_group": "Group",
                       "thickness_vertex_group": 0.2, "shell_vertex_group": "Side.L", "rim_vertex_group": "Side.R"}, few
    yield "SOLIDIFY", {"thickness": 1.5, "thickness_clamp": 0.8, "invert_vertex_group": True, "vertex_group": "Group"}, few
    yield "SOLIDIFY", {"thickness": 1.5, "thickness_clamp": 0.8, "use_thickness_angle_clamp": True}, few
    yield "SOLIDIFY", {"thickness": 1.5, "thickness_clamp": 0.8, "use_thickness_angle_clamp": True, "use_even_offset": True,
                       "offset": 0.3}, few
    yield "SOLIDIFY", {"thickness": 0.1, "bevel_convex": 0.5, "use_quality_normals": True}, few
    yield "SOLIDIFY", {"thickness": 0.1, "bevel_convex": -0.5, "use_rim": False, "use_even_offset": True}, few
    for invert in (False, True):
        yield "MASK", {"vertex_group": "Group", "invert_vertex_group": invert, "threshold": 0.3}, many
        yield "MASK", {"vertex_group": "Group", "invert_vertex_group": invert, "use_smooth": True, "threshold": 0.4}, few
    yield "BUILD", {"frame_start": 1, "frame_duration": 9}, many
    yield "BUILD", {"frame_start": 1, "frame_duration": 9, "use_random_order": True, "seed": 3}, many
    yield "BUILD", {"frame_start": 3, "frame_duration": 9, "use_reverse": True}, few
    yield "UV_WARP", {"offset": (0.2, -0.1), "scale": (1.5, 0.7), "rotation": 0.4}, few
    yield "UV_WARP", {"object_from": 1, "object_to": 2, "vertex_group": "Group", "center": (0.3, 0.6)}, few
    yield "UV_WARP", {"object_from": 1, "object_to": 2, "axis_u": "Z", "axis_v": "X", "uv_layer": "Second"}, few
    all_meshes = [*many, "rings", "flat"]
    yield "SUBSURF", {}, all_meshes
    yield "SUBSURF", {"levels": 2}, all_meshes
    yield "SUBSURF", {"levels": 3}, ["cube", "ngons", "odd"]
    yield "SUBSURF", {"levels": 2, "use_limit_surface": False}, all_meshes
    yield "SUBSURF", {"levels": 1, "use_limit_surface": False, "boundary_smooth": "PRESERVE_CORNERS"}, many
    yield "SUBSURF", {"levels": 2, "boundary_smooth": "PRESERVE_CORNERS"}, many
    yield "SUBSURF", {"levels": 2, "subdivision_type": "SIMPLE"}, all_meshes
    yield "SUBSURF", {"levels": 1, "use_creases": False}, all_meshes
    yield "SUBSURF", {"levels": 4, "use_creases": False}, ["odd", "ngons"]
    for quality in (1, 2, 5, 10):
        yield "SUBSURF", {"levels": 2, "quality": quality}, [*few, "odd"]
    for uv in ("NONE", "PRESERVE_CORNERS", "PRESERVE_CORNERS_AND_JUNCTIONS", "PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE",
               "PRESERVE_BOUNDARIES", "SMOOTH_ALL"):
        yield "SUBSURF", {"levels": 2, "uv_smooth": uv}, [*few, "odd", "holed", "tube", "flat", "rings"]
        yield "SUBSURF", {"levels": 1, "uv_smooth": uv, "use_limit_surface": False}, [*few, "flat", "ico"]
    # Exact booleans with the cube that sticks out of the main object (the fourth one), a flat sheet, a
    # collection, an object without a mesh, and the float solver, which isn't ported.
    for op in ("UNION", "INTERSECT", "DIFFERENCE"):
        yield "BOOLEAN", {"operation": op, "solver": "EXACT", "object": 4}, many
        yield "BOOLEAN", {"operation": op, "solver": "EXACT", "object": 4, "use_hole_tolerant": True, "use_self": True,
                          "material_mode": "TRANSFER"}, few
        yield "BOOLEAN", {"operation": op, "solver": "EXACT", "object": 2, "material_mode": "TRANSFER"}, few
        yield "BOOLEAN", {"operation": op, "solver": "EXACT", "object": 3, "use_hole_tolerant": True}, few
        yield "BOOLEAN", {"operation": op, "solver": "EXACT", "operand_type": "COLLECTION", "collection": "Col"}, few
        yield "BOOLEAN", {"operation": op, "solver": "EXACT", "object": 1}, few
        yield "BOOLEAN", {"operation": op, "solver": "FLOAT", "object": 4}, few
    # The rig (object 5): bones with the names of the vertex groups, one far away and one that doesn't deform.
    yield "ARMATURE", {"object": 5}, many
    yield "ARMATURE", {"object": 5, "use_vertex_groups": False, "use_bone_envelopes": True}, few
    yield "ARMATURE", {"object": 5, "use_bone_envelopes": True}, few
    yield "ARMATURE", {"object": 5, "use_deform_preserve_volume": True}, few
    yield "ARMATURE", {"object": 5, "use_deform_preserve_volume": True, "use_bone_envelopes": True}, few
    yield "ARMATURE", {"object": 5, "vertex_group": "Side.L"}, few
    yield "ARMATURE", {"object": 5, "vertex_group": "Side.L", "invert_vertex_group": True, "use_bone_envelopes": True}, few
    yield "ARMATURE", {"use_bone_envelopes": True}, ["cube"]
    # Two mixed: the second starts from where the points were before the first, by the weights of its group.
    yield [("ARMATURE", {"object": 5}), ("ARMATURE", {"object": 5, "use_multi_modifier": True,
           "use_vertex_groups": False, "use_bone_envelopes": True, "vertex_group": "Side.R"})], None, few
    yield [("ARMATURE", {"object": 5, "use_deform_preserve_volume": True}),
           ("ARMATURE", {"object": 5, "use_multi_modifier": True, "vertex_group": "Group", "invert_vertex_group": True}),
           ("ARMATURE", {"object": 5, "use_multi_modifier": True, "use_bone_envelopes": True})], None, few
    yield [("ARMATURE", {"object": 5}), ("SMOOTH", {}), ("ARMATURE", {"object": 5, "use_multi_modifier": True,
           "vertex_group": "Side.L"})], None, few
    # Several one after another.
    yield [("MIRROR", {}), ("BEVEL", {"segments": 2, "width": 0.05}), ("SMOOTH", {})], None, few
    yield [("ARRAY", {"count": 3}), ("SIMPLE_DEFORM", {"angle": 2.0}), ("WELD", {"merge_threshold": 0.1}),
           ("TRIANGULATE", {})], None, few
    yield [("MIRROR", {}), ("SUBSURF", {"levels": 1}), ("SUBSURF", {"levels": 1}), ("DISPLACE", {"strength": 0.1})], None, few
    # Screw and UV Project come last so that the cases before keep their numbers (the sample takes every third).
    yield "SCREW", {}, many
    for axis in "XY":
        yield "SCREW", {"axis": axis}, few
    yield "SCREW", {"angle": 1.5, "screw_offset": 0.5, "steps": 6, "iterations": 2}, many
    yield "SCREW", {"angle": 6.2831855, "screw_offset": 0.3, "steps": 5}, few
    yield "SCREW", {"use_merge_vertices": True, "merge_threshold": 0.5}, many
    yield "SCREW", {"use_merge_vertices": True, "merge_threshold": 0.3, "angle": 3.0, "axis": "Y", "steps": 5}, few
    yield "SCREW", {"use_merge_vertices": True, "merge_threshold": 0.4, "axis": "X", "iterations": 2, "steps": 4}, few
    yield "SCREW", {"use_normal_calculate": True}, many
    yield "SCREW", {"use_normal_calculate": True, "angle": -2.0, "axis": "X", "steps": 8}, many
    yield "SCREW", {"use_normal_calculate": True, "use_normal_flip": True, "axis": "Y", "screw_offset": -0.4}, many
    yield "SCREW", {"use_normal_flip": True, "use_smooth_shade": False}, few
    yield "SCREW", {"use_smooth_shade": False, "steps": 3, "render_steps": 20}, few
    yield "SCREW", {"object": 1}, few
    yield "SCREW", {"object": 1, "use_object_screw_offset": True, "angle": 1.0, "steps": 7,
                    "use_normal_calculate": True}, few
    yield "SCREW", {"object": 1, "use_merge_vertices": True, "merge_threshold": 0.6, "axis": "X"}, few
    yield "SCREW", {"use_stretch_u": True, "use_stretch_v": True, "angle": 2.5, "steps": 5}, many
    yield "SCREW", {"use_stretch_u": True}, few
    yield "SCREW", {"use_stretch_v": True, "iterations": 3, "steps": 4, "angle": 1.0}, few
    yield "SCREW", {"steps": 2, "angle": 0.7}, few
    yield "UV_PROJECT", {"projectors": [1]}, many
    yield "UV_PROJECT", {"projectors": [3], "uv_layer": "Second"}, few
    yield "UV_PROJECT", {"projectors": [1, 3], "uv_layer": "UVMap"}, many
    yield "UV_PROJECT", {"projectors": [3, 4, 1], "uv_layer": "New"}, few
    yield "UV_PROJECT", {"projectors": [], "uv_layer": "New"}, few
    yield "UV_PROJECT", {"projectors": [2, 1], "aspect_x": 2.0, "scale_y": 0.5}, few
    yield "LAPLACIANSMOOTH", {}, many
    yield "LAPLACIANSMOOTH", {"lambda_factor": 1.0, "iterations": 3}, many
    yield "LAPLACIANSMOOTH", {"lambda_factor": 0.5, "lambda_border": 0.4, "iterations": 2}, many
    yield "LAPLACIANSMOOTH", {"use_normalized": True, "lambda_factor": 0.7, "lambda_border": 0.3}, many
    yield "LAPLACIANSMOOTH", {"use_normalized": True, "lambda_factor": 1.5, "iterations": 4}, few
    yield "LAPLACIANSMOOTH", {"use_volume_preserve": True, "lambda_factor": 1.2, "iterations": 2}, many
    yield "LAPLACIANSMOOTH", {"use_volume_preserve": True, "use_normalized": True, "lambda_factor": 0.9}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": -0.8, "lambda_border": -0.5, "iterations": 2}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": 0.6, "lambda_border": -0.5, "use_normalized": True}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": 1.0, "use_y": False}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": 1.0, "use_x": False, "use_z": False, "iterations": 2}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": 1.0, "vertex_group": "Group"}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": 1.0, "vertex_group": "Side.L", "invert_vertex_group": True,
                              "use_normalized": True}, few
    yield "LAPLACIANSMOOTH", {"lambda_factor": 4.0, "lambda_border": 4.0}, few
    yield "LAPLACIANSMOOTH", {"use_x": False, "use_y": False, "use_z": False}, few
    # Corrective Smooth. "bind": bound (with the modifiers before it off) before the stack is evaluated.
    yield "CORRECTIVE_SMOOTH", {}, many
    yield "CORRECTIVE_SMOOTH", {"smooth_type": "LENGTH_WEIGHTED"}, many
    yield "CORRECTIVE_SMOOTH", {"factor": 1.0, "iterations": 10, "scale": 1.5}, many
    yield "CORRECTIVE_SMOOTH", {"factor": 0.2, "iterations": 3, "scale": 0.4, "smooth_type": "LENGTH_WEIGHTED"}, few
    yield "CORRECTIVE_SMOOTH", {"use_only_smooth": True}, many
    yield "CORRECTIVE_SMOOTH", {"use_only_smooth": True, "smooth_type": "LENGTH_WEIGHTED", "factor": 0.8}, few
    yield "CORRECTIVE_SMOOTH", {"use_pin_boundary": True}, many
    yield "CORRECTIVE_SMOOTH", {"use_pin_boundary": True, "smooth_type": "LENGTH_WEIGHTED", "iterations": 8}, many
    yield "CORRECTIVE_SMOOTH", {"vertex_group": "Group"}, few
    yield "CORRECTIVE_SMOOTH", {"vertex_group": "Side.L", "invert_vertex_group": True, "use_pin_boundary": True}, few
    yield "CORRECTIVE_SMOOTH", {"vertex_group": "Group", "smooth_type": "LENGTH_WEIGHTED", "use_only_smooth": True}, few
    yield "CORRECTIVE_SMOOTH", {"rest_source": "BIND"}, few
    yield "CORRECTIVE_SMOOTH", {"rest_source": "BIND", "use_only_smooth": True}, few
    twist = ("SIMPLE_DEFORM", {"deform_method": "TWIST", "angle": 0.8})
    bend = ("SIMPLE_DEFORM", {"deform_method": "BEND", "angle": 1.0, "deform_axis": "X"})
    yield [twist, ("CORRECTIVE_SMOOTH", {})], None, many
    yield [bend, ("CORRECTIVE_SMOOTH", {"smooth_type": "LENGTH_WEIGHTED", "scale": 0.7})], None, many
    yield [twist, ("CORRECTIVE_SMOOTH", {"use_pin_boundary": True, "vertex_group": "Group"})], None, few
    yield [twist, ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True})], None, many
    yield [bend, ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True, "smooth_type": "LENGTH_WEIGHTED",
                                        "iterations": 7, "scale": 1.3})], None, many
    yield [twist, ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True, "use_pin_boundary": True,
                                        "vertex_group": "Side.R", "invert_vertex_group": True})], None, few
    yield [bend, ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True, "use_only_smooth": True})], None, few
    # The vertex count changes: the rest shape no longer fits.
    yield [("MIRROR", {}), ("CORRECTIVE_SMOOTH", {})], None, few
    yield [("MIRROR", {}), ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True})], None, few


    # Values no case above has, two of them bound in one stack, and bound to the points as the stack makes them.
    yield "CORRECTIVE_SMOOTH", {"iterations": 0, "scale": 2.0}, few
    yield "CORRECTIVE_SMOOTH", {"factor": 0.0}, few
    yield "CORRECTIVE_SMOOTH", {"factor": -0.4, "scale": -1.0}, few
    yield "CORRECTIVE_SMOOTH", {"factor": 1.6, "smooth_type": "LENGTH_WEIGHTED"}, few
    yield [twist, ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True}), bend,
           ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": "HERE", "iterations": 8})], None, few
    turned = ("SIMPLE_DEFORM", {"deform_method": "TWIST", "keys": {"angle": (0.2, 1.1)}})
    yield [turned, ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": "HERE"})], None, few
    yield [("ARRAY", {"keys": {"count": (1, 2)}}), ("CORRECTIVE_SMOOTH", {"rest_source": "BIND", "bind": True})], None, few

    # Laplacian Deform: unbound, bound and not moved, moved by its anchors.
    lap = lambda group="Group", **props: ("LAPLACIANDEFORM", {"vertex_group": group, "bind": True, **props})
    yield "LAPLACIANDEFORM", {}, few
    yield "LAPLACIANDEFORM", {"vertex_group": "Group"}, few
    yield "LAPLACIANDEFORM", lap()[1], many
    yield "LAPLACIANDEFORM", lap("Missing")[1], few
    yield [twist, lap()], None, many
    yield [bend, lap("Side.L", iterations=5)], None, many
    yield [twist, lap(invert_vertex_group=True, iterations=3)], None, many
    yield [bend, lap("Side.L", invert_vertex_group=True, iterations=20)], None, few
    yield [twist, lap(bind="HERE"), bend, lap("Side.L", iterations=2)], None, few
    yield [("MIRROR", {}), lap()], None, few
    yield [("MIRROR", {}), lap(bind="HERE")], None, few
    # Evaluated twice, the second time with the system of the first.
    yield [turned, lap()], None, many
    yield [turned, lap("Side.L", keys={"iterations": (1, 4)})], None, few
    yield [("ARRAY", {"keys": {"count": (1, 2)}}), lap()], None, few
    yield [("TRIANGULATE", {"keys": {"show_viewport": (False, True)}}), lap()], None, few

    # Surface Deform. "target": the mesh of the target when it is bound, "now": its mesh afterwards (else the same
    # one bent, "~name"), "turn": False if it isn't turned afterwards, "then": settings made after the bind, "at": "same"
    # with both objects at the origin, "unbind": the operator runs twice.
    surf = lambda target="ico", **props: ("SURFACE_DEFORM", {"target": target, "bind": True, **props})
    yield "SURFACE_DEFORM", {}, few
    yield "SURFACE_DEFORM", {"bind": True}, few
    yield "SURFACE_DEFORM", {"target": "ico"}, few
    for target in ("ico", "hexes", "sheet"):
        yield *surf(target), many
    for target in ("cube", "quad", "torus", "tube", "holed", "monkey", "doubled", "rings", "flat"):
        yield *surf(target), few
    for falloff in (2.0, 7.5, 16.0):
        yield *surf("hexes", falloff=falloff), few
    for strength in (0.5, -1.0, 2.0, 0.0):
        yield *surf("cube", strength=strength), few
    for invert in (False, True):
        for sparse in (False, True):
            limits = {"invert_vertex_group": invert, "use_sparse_bind": sparse}
            yield *surf("torus", vertex_group="Group", **limits), many
            yield *surf("hexes", vertex_group="Missing", **limits), few
            yield *surf("ico", **limits), few
            yield *surf("ico", vertex_group="Side.L", then={"vertex_group": "Group"}, **limits), few
    yield *surf(then={"strength": 0.0}), few
    yield *surf(then={"falloff": 9.0, "use_sparse_bind": True, "strength": 0.3}), few
    yield *surf(unbind=True), few
    # Bound and not moved; target and mesh one on the other, and vertices on and over the middles of faces.
    yield *surf("sheet", now="sheet", turn=False), few
    on_grid = ["grid", "cube", "quad", "sheet"]
    for target in ("grid", "half", "half_low", "cube"):
        yield *surf(target, at="same"), on_grid
        yield *surf(target, at="same", now=target, turn=False), on_grid
    yield *surf("half", at="same", falloff=2.0), on_grid
    # Another target than the one it was bound to: more vertices, fewer, other faces.
    for now in ("sheet_more", "quad", "sheet_tris"):
        yield *surf("sheet", now=now), few
        yield *surf("sheet", now=now, then={"strength": 0.0}), few
    # Targets nothing can be bound to.
    for target in ("ngons", "odd", "empty", "overlap", "straight", "sliver", "needle"):
        yield *surf(target), few
        yield *surf(target, use_sparse_bind=True, vertex_group="Group"), few
    yield [twist, surf()], None, many
    yield [twist, surf("hexes", bind="HERE")], None, many
    yield [("MIRROR", {}), surf()], None, few
    yield [("MIRROR", {}), surf(bind="HERE")], None, few
    yield [twist, surf(bind="HERE"), bend, surf(bind="HERE", falloff=2.0, strength=0.5)], None, few
    yield [twist, surf(bind="HERE"), bend, surf()], None, few

    # Mesh Deform, with the names of Surface Deform; "target" is the cage. Precision 5 is the default.
    cage = lambda target="box", **props: ("MESH_DEFORM", {"target": target, "bind": True, "precision": 3, **props})
    yield "MESH_DEFORM", {}, few
    yield "MESH_DEFORM", {"bind": True}, few
    yield "MESH_DEFORM", {"target": "box"}, few
    for dynamic in (False, True):
        kind = {"use_dynamic_bind": dynamic}
        for precision in (2, 3, 4):
            yield *cage(precision=precision, **kind), few
            yield *cage("pocket", precision=precision, **kind), few
        yield *cage("room", **kind), many
        yield *cage("room", precision=4, **kind), few
        yield *cage("pocket", precision=5, **kind), ["ico", "torus"]
        yield *cage("ico", precision=5, **kind), ["cube"]
        for target in ("barrel", "open", "inside_out", "twins", "frame", "plate", "small", "empty", "quad", "torus", "tube",
                       "holed", "ngons", "odd", "doubled", "monkey"):
            yield *cage(target, precision=4, **kind), few
        # Mesh and cage one on the other, and a cage that doesn't move.
        for target in ("cube", "box", "pocket"):
            yield *cage(target, at="same", **kind), ["cube", "ico", "grid", "torus"]
            yield *cage(target, at="same", now=target, turn=False, **kind), ["cube", "ico"]
        for invert in (False, True):
            limits = {"invert_vertex_group": invert, **kind}
            yield *cage(vertex_group="Group", **limits), many
            yield *cage("pocket", vertex_group="Missing", **limits), few
            yield *cage(**limits), few
            yield *cage(vertex_group="Side.L", then={"vertex_group": "Group"}, **limits), few
        yield *cage(then={"precision": 6}, **kind), few
        yield *cage(unbind=True, **kind), few
        # Another cage than the one it was bound to: fewer vertices, more, as many.
        for now in ("small", "room", "inside_out"):
            yield *cage(now=now, **kind), few
        for before in (True, "HERE"):
            yield [twist, cage(bind=before, **kind)], None, many
            # As many vertices as it was bound with, or not.
            yield [("MIRROR", {}), cage(bind=before, **kind)], None, few
            yield [twist, cage(bind="HERE", **kind), bend, cage("pocket", bind=before, precision=4, **kind)], None, few
        multi = {"object": 5, "use_multi_modifier": True}
        yield [cage(**kind), ("ARMATURE", multi)], None, few
        yield [("ARMATURE", {"object": 5}), cage(**kind), ("ARMATURE", {**multi, "vertex_group": "Group"})], None, few


def bind_stack(main, stack, known):
    """Binds the Corrective Smooth, Laplacian Deform, Surface Deform and Mesh Deform modifiers of the stack that ask for it, as the operator does
    it: with the modifiers before it off, so that its rest shape is the mesh as stored, or on ("HERE"). Returns ({pointer: number},
    {number: the points it was bound to}, what the modifiers of BOUND_TO were bound to); the pointers are the bound
    arrays', which the settings name by number."""
    numbers, coords, surfaces = {}, {}, []
    for n, (kind, props) in enumerate(stack):
        if kind not in ("CORRECTIVE_SMOOTH", "LAPLACIANDEFORM", *BOUND_TO) or not props.get("bind"):
            continue
        md = main.modifiers[n]
        before = list(main.modifiers[:n])
        shown = [m.show_viewport for m in before]
        for m in before if props["bind"] != "HERE" else []:
            m.show_viewport = False
        bpy.context.view_layer.objects.active = main
        if kind in BOUND_TO:
            stored = [settings(m, {**known, **numbers}) for m in main.modifiers[: n + 1]]
        with bpy.context.temp_override(object=main, active_object=main):
            if kind == "LAPLACIANDEFORM":
                result = bpy.ops.object.laplaciandeform_bind(modifier=md.name)
            elif kind in BOUND_TO:
                bind_it = bpy.ops.object.surfacedeform_bind if kind == "SURFACE_DEFORM" else bpy.ops.object.meshdeform_bind
                for _ in range(2 if props.get("unbind") else 1):
                    result = bind_it(modifier=md.name)
            else:
                result = bpy.ops.object.correctivesmooth_bind(modifier=md.name)
        if kind in BOUND_TO:
            # The target as it was bound to, and the modifiers before it still off: why a bind failed.
            graph = bpy.context.evaluated_depsgraph_get()
            graph.update()
            error = error_of(main.evaluated_get(graph).modifiers[n])
        for m, was in zip(before, shown):
            m.show_viewport = was
        bpy.context.evaluated_depsgraph_get().update()
        if kind in BOUND_TO:
            if not props.get("unbind"):
                bind = (surface_bind if kind == "SURFACE_DEFORM" else mesh_bind)(md, 200 + n, numbers)
                surfaces.append({"number": 200 + n, "md": stored, "bind": bind, "error": error})
            continue
        # `bind_coords` and `bind_coords_num` of CorrectiveSmoothModifierData (offsets 128 and 144), `vertexco` and
        # `verts_num` of LaplacianDeformModifierData (200 and 192).
        size, _ = LAYOUTS[STRUCTS[kind]]
        raw = ctypes.string_at(md.as_pointer(), size)
        ptr, num = int.from_bytes(raw[128:136], "little"), int.from_bytes(raw[144:148], "little")
        if kind == "LAPLACIANDEFORM":
            ptr, num = int.from_bytes(raw[200:208], "little"), int.from_bytes(raw[192:196], "little")
            if not ptr:
                # Without its group it isn't bound.
                continue
        assert ptr, "the bind did not happen"
        count = num
        print("bound", md.name, "num in memory", num, "vertices", count)
        floats = (ctypes.c_float * (3 * count)).from_address(ptr)
        numbers[ptr] = 200 + n
        coords[str(200 + n)] = [[floats[3 * i], floats[3 * i + 1], floats[3 * i + 2]] for i in range(count)]
    return numbers, coords, surfaces


def surface_bind(md, number, numbers):
    """What SurfaceDeformModifierData has bound: `verts` (at 144), the counts (from 164), `mat` (184)."""
    raw = ctypes.string_at(md.as_pointer(), 320)
    pointer = lambda data, at: int.from_bytes(data[at : at + 8], "little")
    whole = lambda data, at: int.from_bytes(data[at : at + 4], "little")
    verts, num = pointer(raw, 144), whole(raw, 168)
    if not verts:
        return None
    numbers[verts] = number
    out = []
    data = ctypes.string_at(verts, 16 * num)
    for v in range(num):
        binds, binds_num, index = pointer(data, 16 * v), whole(data, 16 * v + 8), whole(data, 16 * v + 12)
        places = []
        for b in range(binds_num):
            bind = ctypes.string_at(binds + 32 * b, 32)
            corners, mode = whole(bind, 8), whole(bind, 12)
            weights = (ctypes.c_float * (corners if mode == 1 else 3)).from_address(pointer(bind, 16))
            inds = (ctypes.c_uint * corners).from_address(pointer(bind, 0))
            places.append([mode, ref.floats([*struct.unpack("<2f", bind[24:32]), *weights]), list(inds)])
        out.append([index, places])
    return {"mat": raw[184:248].hex(), "counts": struct.unpack("<4I", raw[164:180]), "verts": out}


def sampled(items):
    """Some thousand of them at most."""
    return list(items[:: max(1, len(items) // 1000)])


def mesh_bind(md, number, numbers):
    """What MeshDeformModifierData has bound: the counts, the matrix (and the grid of a dynamic bind), the cage, of the
    other arrays every nth number."""
    raw = ctypes.string_at(md.as_pointer(), LAYOUTS["MeshDeformModifierData"][0])
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "dna", "src", "generated.rs")
    if not OFFSETS:
        text = open(path, encoding="utf-8").read()
        OFFSETS.update({f: int(n) for f, n in re.findall(r"offset_of!\(MeshDeformModifierData, (\w+)\) == (\d+)", text)})
    whole = lambda field: struct.unpack_from("<i", raw, OFFSETS[field])[0]
    array = lambda field, kind, num: (kind * num).from_address(struct.unpack_from("<Q", raw, OFFSETS[field])[0])
    cagecos = struct.unpack_from("<Q", raw, OFFSETS["bindcagecos"])[0]
    if not cagecos:
        return None
    numbers[cagecos] = number
    verts, cage, influences, size = (whole(f) for f in ("verts_num", "cage_verts_num", "influences_num", "dyngridsize"))
    mat = raw[OFFSETS["bindmat"] : OFFSETS["bindmat"] + 64].hex()
    if md.use_dynamic_bind:
        mat += raw[OFFSETS["dyncellmin"] : OFFSETS["dyncellmin"] + 16].hex()
        pairs = array("dyninfluences", ctypes.c_int, 2 * influences)
        cells = array("dyngrid", ctypes.c_int, 2 * size**3)
        ints = [sampled(cells[::2]), sampled(cells[1::2]), sampled(array("dynverts", ctypes.c_int, verts)[:])]
    else:
        size = 0
        pairs = array("bindinfluences", ctypes.c_int, 2 * influences) if influences else []
        ints = [sampled(array("bindoffsets", ctypes.c_int, verts + 1)[:])] if verts else [[]]
    weights = struct.unpack(f"<{influences}f", struct.pack(f"<{influences}i", *pairs[1::2]))
    return {"counts": [verts, cage, influences, size], "mat": mat,
            "cagecos": ref.floats(array("bindcagecos", ctypes.c_float, 3 * cage)[:]),
            "ints": [*ints, sampled(pairs[::2])], "weights": ref.floats(sampled(weights))}


# Where the fields of MeshDeformModifierData are.
OFFSETS = {}


def cages(meshes):
    """Meshes for Mesh Deform to be bound to."""
    def box(cuts, low, high, more=()):
        bm = bmesh.new()
        for lo, hi in ((low, high), *more):
            made = bmesh.ops.create_cube(bm, size=1.0)["verts"]
            for v in made:
                v.co = [lo[i] + (hi[i] - lo[i]) * (v.co[i] + 0.5) for i in range(3)]
        if cuts:
            bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=cuts, use_grid_fill=True)
        return bm

    def prism(outline, height):
        n = len(outline)
        verts = [(x, y, z * height(i)) for z in (-1, 1) for i, (x, y) in enumerate(outline)]
        sides = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
        return verts, [], [tuple(range(n))[::-1], tuple(range(n, 2 * n)), *sides]

    around = [(2.6 * math.cos(i * math.pi / 5), 2.4 * math.sin(i * math.pi / 5)) for i in range(10)]
    made = {
        "box": box(1, (-2.5, -2.4, -2.3), (2.4, 2.5, 2.6)),
        "room": box(2, (-3, -3, -2.5), (7, 6, 2.5)),
        "small": box(0, (-0.7, -0.7, -0.6), (0.8, 0.7, 0.9)),
        "twins": box(0, (-2.2, -1.5, -1.5), (0.4, 1.4, 1.5), [((-0.3, -1.8, -1.2), (2.3, 1.6, 1.7))]),
        # A room with a deep notch, whose floor and ceiling are concave.
        "pocket": prism([(-3, -3), (3, -3), (3, 3), (1, 3), (0.8, -0.7), (-0.9, -0.8), (-1, 3), (-3, 3)], lambda i: 2.5),
        # The faces above and below aren't flat.
        "barrel": prism(around, lambda i: 2.2 + 0.3 * math.sin(2.1 * i)),
        "plate": ([(-3, -3, 0), (3, -3, 0), (3, 3, 0), (-3, 3, 0)], [], [(0, 1, 2, 3)]),
    }
    for name in ("open", "inside_out", "frame"):
        bm = made[name] = box(1, (-2.5, -2.4, -2.3), (2.4, 2.5, 2.6))
        if name == "open":
            bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.calc_center_median().z > 2.5], context="FACES")
        elif name == "frame":
            bmesh.ops.delete(bm, geom=bm.faces[:], context="FACES_ONLY")
        else:
            bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
    for name, parts in made.items():
        meshes[name] = me = bpy.data.meshes.new(name)
        if isinstance(parts, tuple):
            me.from_pydata(*parts)
        else:
            parts.to_mesh(me)
            parts.free()
    return made


def surface_targets(meshes):
    """More meshes for Surface Deform and Mesh Deform to be bound to, and all of their targets bent (`~name`)."""
    hexes, corners, faces = [], {}, []
    for i in range(4):
        for j in range(4):
            x, y = 1.05 * i - 1.6, 0.7 * math.sqrt(3.0) * (j + i % 2 / 2) - 2.2
            ring = []
            for k in range(6):
                co = (round(x + 0.7 * math.cos(k * math.pi / 3), 3), round(y + 0.7 * math.sin(k * math.pi / 3), 3))
                if co not in corners:
                    corners[co] = len(hexes)
                    hexes.append((*co, 0.2 * math.sin(1.7 * co[0] + co[1])))
                ring.append(corners[co])
            # A few of them in two parts.
            faces += [ring] if (i + 2 * j) % 5 else [ring[:4], [ring[0], *ring[3:]]]
    strip = lambda *more: [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (2, 0, 0.3), (2, 1, 0.3), *more]
    made = {
        "hexes": (hexes, [], faces),
        # The last face has two corners at one place, one in the middle of an edge, hardly any height.
        "overlap": (strip((3, 0, 0), (3, 0, 0)), [], [(0, 1, 2, 3), (1, 4, 5, 2), (4, 6, 7, 5)]),
        "straight": (strip((3, 0, 0), (3, 1, 0), (3, 0.5, 0)), [], [(0, 1, 2, 3), (1, 4, 5, 2), (4, 6, 8, 7, 5)]),
        "sliver": (strip((2.0000002, 0.5, 0.3)), [], [(0, 1, 2, 3), (1, 4, 5, 2), (4, 6, 5)]),
        "needle": (strip((9, 0.000001, 0.3)), [], [(0, 1, 2, 3), (1, 4, 5, 2), (4, 1, 6)]),
    }
    for name, parts in made.items():
        meshes[name] = me = bpy.data.meshes.new(name)
        me.from_pydata(*parts)
    # Bent, and with other counts than the sheet.
    sheet = meshes["sheet"]
    verts, faces = [v.co[:] for v in sheet.vertices], [p.vertices[:] for p in sheet.polygons]
    meshes["sheet_more"] = bpy.data.meshes.new("sheet_more")
    meshes["sheet_more"].from_pydata([*verts, (4, 0, 0), (5, 0, 0), (4, 1, 0)], [], [*faces, tuple(len(verts) + i for i in range(3))])
    meshes["sheet_tris"] = bpy.data.meshes.new("sheet_tris")
    meshes["sheet_tris"].from_pydata(verts, [], [t for f in faces for t in ((f[0], *f[1:3]), (f[0], *f[2:]))])
    more = cages(meshes)
    grid = meshes["grid"]
    ends = [grid.edges[0].vertices[i] for i in range(2)]
    step = max(abs(a - b) for a, b in zip(grid.vertices[ends[0]].co, grid.vertices[ends[1]].co))
    for name, z in (("half", 0.0), ("half_low", -0.5)):
        meshes[name] = grid.copy()
        for v in meshes[name].vertices:
            v.co = (v.co.x + step / 2, v.co.y + step / 2, v.co.z + z)
    for name in ("ico", "hexes", "sheet", "cube", "quad", "torus", "tube", "holed", "monkey", "doubled", "rings", "flat",
                 "grid", "half", "half_low", *made, "ngons", "odd", "empty", *more):
        if f"~{name}" not in meshes:
            meshes[f"~{name}"] = me = meshes[name].copy()
            for v in me.vertices:
                x, y, z = v.co
                v.co = (x + 0.15 * math.sin(3 * y + 1), y + 0.1 * math.cos(2 * x), z + 0.25 * math.sin(2 * x + y))
    for name, me in meshes.items():
        me.name = name


def needs_patches(stack, me):
    """Whether points of a subdivision surface lie between those its patches end at: there the original has
    Gregory patches around vertices without four edges, which aren't ported yet."""
    for kind, props in stack:
        if kind != "SUBSURF" or not props.get("use_limit_surface", True):
            continue
        if props.get("subdivision_type") == "SIMPLE":
            return props.get("levels", 1) > 1 and any(p.loop_total != 4 for p in me.polygons)
        return props.get("levels", 1) > props.get("quality", 3)
    return False


def plain(x):
    if isinstance(x, (set, frozenset)):
        return sorted(x)
    if isinstance(x, Matrix):
        return [v for row in x for v in row]
    return x


def scene_objects(meshes):
    """The object with the modifiers, and three others."""
    collection = bpy.context.scene.collection
    object_props = []
    turn = Matrix.Rotation(0.4, 4, "Z") @ Matrix.Rotation(0.3, 4, "X")
    for name, mesh, mat in (
        ("Main", "cube", Matrix.Translation((0.2, -0.1, 0.4)) @ turn @ Matrix.Diagonal((1.0, 0.8, 1.2, 1.0))),
        ("Empty", None, Matrix.Translation((0.6, 0.3, 0.2)) @ Matrix.Rotation(0.5, 4, "Y")),
        ("Cap", "quad", Matrix.Translation((-0.4, 0.8, 0.1)) @ Matrix.Rotation(0.7, 4, "X") @ Matrix.Scale(1.1, 4)),
        ("Other", "sheet", Matrix.Translation((1.5, 0.0, -0.5)) @ turn),
        ("Cube2", "cube", Matrix.Translation((0.5, 0.35, 0.2)) @ Matrix.Rotation(0.5, 4, "Y") @ Matrix.Scale(0.8, 4)),
    ):
        ob = bpy.data.objects.new(name, meshes[mesh] if mesh else None)
        ob.matrix_world = mat
        collection.objects.link(ob)
        object_props.append((ob, mesh))
    object_props.append((rig_object(collection), None))
    bpy.context.view_layer.update()
    return object_props


def rig_object(collection):
    """An armature with bones named as the vertex groups, posed. Saved beside the reference for the test."""
    arm = bpy.data.armatures.new("Rig")
    rig = bpy.data.objects.new("Rig", arm)
    rig.matrix_world = Matrix.Translation((0.1, 0.2, -0.1)) @ Matrix.Rotation(0.3, 4, "Z")
    collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, head, tail, parent, radii, segments, deform in (
        ("Group", (0.0, 0.0, -0.6), (0.0, 0.1, 0.3), None, (0.3, 0.2, 0.4, 1.0), 1, True),
        ("Side.L", (0.3, 0.0, 0.0), (1.0, 0.2, 0.3), "Group", (0.2, 0.15, 0.3, 0.8), 3, True),
        ("Side.R", (-0.3, 0.0, 0.1), (-1.0, -0.1, 0.2), "Group", (0.25, 0.1, 0.25, 1.5), 1, True),
        ("far", (3.0, 3.0, 3.0), (3.5, 3.0, 3.0), None, (0.1, 0.1, 0.2, 1.0), 1, True),
        ("nodef", (0.0, -0.4, 0.0), (0.0, -0.9, 0.0), "Group", (0.4, 0.4, 0.5, 1.0), 1, False),
    ):
        b = arm.edit_bones.new(name)
        b.head, b.tail = head, tail
        b.head_radius, b.tail_radius, b.envelope_distance, b.envelope_weight = radii
        b.bbone_segments, b.use_deform = segments, deform
        if parent:
            b.parent = arm.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    for name, rotation, location, scale in (
        ("Group", (0.3, 0.0, 0.2), (0.0, 0.1, 0.05), (1.0, 1.0, 1.0)),
        ("Side.L", (0.0, 0.0, 0.5), (0.0, 0.0, 0.0), (1.2, 1.0, 1.0)),
        ("Side.R", (0.0, -0.4, 0.0), (0.05, 0.0, 0.0), (1.0, 0.9, 1.0)),
        ("nodef", (0.6, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ):
        pb = rig.pose.bones[name]
        pb.rotation_mode = "XYZ"
        pb.rotation_euler, pb.location, pb.scale = rotation, location, scale
    return rig


def write_rig(path, rig):
    """The rig in a scene of its own, which the dependency graph poses in the test."""
    scene = bpy.data.scenes.new("RigScene")
    scene.collection.objects.link(rig)
    bpy.data.libraries.write(os.path.abspath(path), {scene}, compress=True)


def reference_rig(path):
    """Only the rig's file, as `reference_all` writes it beside its reference."""
    meshes = ref.test_meshes()
    *_, (rig, _) = scene_objects(meshes)
    write_rig(path, rig)


def reference_all(path, only=None, step=1, largest=None):
    meshes = ref.test_meshes()
    surface_targets(meshes)
    for name, me in meshes.items():
        for i in range(3):
            me.materials.append(bpy.data.materials.new(f"{name}{i}"))
    (main, _), *others = scene_objects(meshes)
    rig = others[-1][0]
    write_rig(path[: -len(".json.gz")] + "_rig.blend", rig)
    for me in meshes.values():
        main.data = me
        for group in GROUPS:
            main.vertex_groups.new(name=group)
    numbers = {ob.as_pointer(): i + 1 for i, (ob, _) in enumerate(others)}
    col = bpy.data.collections.new("Col")
    col.objects.link(others[1][0])
    col.objects.link(others[3][0])
    numbers[col.as_pointer()] = 100
    # The target of Surface Deform and cage of Mesh Deform, with the mesh a case names and two places.
    surface = bpy.data.objects.new("Surface", meshes["quad"])
    bpy.context.scene.collection.objects.link(surface)
    numbers[surface.as_pointer()] = 300
    main_at = main.matrix_world.copy()
    surface_at = main_at @ Matrix.Translation((0.1, 0.05, -0.2)) @ Matrix.Rotation(0.2, 4, "Y")
    surface_later = Matrix.Translation((0.4, -0.3, 0.2)) @ Matrix.Rotation(0.6, 4, "X") @ surface_at
    matrix = lambda ob: [x for col in ob.matrix_world.transposed() for x in col]
    objects = {"0": {"mat": matrix(main), "mesh": None}}
    objects.update({str(i + 1): {"mat": matrix(ob), "mesh": mesh} for i, (ob, mesh) in enumerate(others)})
    objects[str(len(others))]["rig"] = rig.name
    scene = bpy.context.scene
    scene.frame_set(5)
    out, used, n = [], set(), 0
    for what, props, names in cases():
        stack = [(what, props)] if props is not None else what
        label = what if props is not None else "stack"
        if only and label not in only:
            continue
        for name in names:
            n += 1
            if (n - 1) % step:
                continue
            if step > 1 and needs_patches(stack, meshes[name]):
                continue
            main.data = meshes[name]
            main.modifiers.clear()
            if any("keys" in props for _, props in stack):
                scene.frame_set(4)
            for kind, props in stack:
                keys = props.get("keys", {})
                props = {k: v for k, v in props.items() if k not in ("bind", "keys", "now", "turn", "then", "at", "unbind")}
                md = main.modifiers.new(kind, kind)
                if kind in BOUND_TO and "target" in props:
                    surface.data = meshes[props.pop("target")]
                    setattr(md, BOUND_TO[kind], surface)
                link = {k: [others[x - 1][0] for x in v] if k == "projectors" else bpy.data.collections[v] if k == "collection" else others[v - 1][0] if isinstance(getattr(md, k, 0), (bpy.types.Object, type(None))) and isinstance(v, int)
                        else v for k, v in props.items()}
                settings_of(md, link)
                for prop, values in keys.items():
                    for frame, value in zip((5, 4), reversed(values)):
                        setattr(md, prop, value)
                        md.keyframe_insert(prop, frame=frame)
            count = len(main.modifiers)
            sdef = next((props for kind, props in stack if kind in BOUND_TO), None)
            if sdef is not None:
                same = sdef.get("at") == "same"
                main.matrix_world = Matrix() if same else main_at
                surface.matrix_world = Matrix() if same else surface_at
                bpy.context.view_layer.update()
                target = {"bind": {"mat": matrix(surface), "mesh": surface.data.name}}
            bind = bind_stack(main, stack, numbers)
            if sdef is not None:
                if "target" in sdef:
                    surface.data = meshes[sdef.get("now", "~" + sdef["target"])]
                if sdef.get("turn", True):
                    surface.matrix_world = surface_later
                for md, (_, props) in zip(main.modifiers, stack):
                    settings_of(md, props.get("then", {}))
                bpy.context.view_layer.update()
                target["now"] = {"mat": matrix(surface), "mesh": surface.data.name}
            before = None
            if any("keys" in props for _, props in stack):
                bpy.context.evaluated_depsgraph_get().update()
                before = [settings(md, {**numbers, **bind[0]}) for md in main.modifiers[:count]]
                scene.frame_set(5)
            if stack[-1][0] == "SUBSURF":
                # One that comes last is left to the drawing code. This one gives back what it gets.
                settings_of(main.modifiers.new("After", "EDGE_SPLIT"), {"use_edge_angle": False, "use_edge_sharp": False})
            graph = bpy.context.evaluated_depsgraph_get()
            graph.update()
            evaluated = main.evaluated_get(graph).data
            got = ref.dump(evaluated)
            got["mats"] = [m.name if m else None for m in evaluated.materials]
            case = {
                "op": label,
                "in": name,
                "args": {k: plain(v) for _, p in stack for k, v in p.items()},
                "md": [settings(md, {**numbers, **bind[0]}) for md in main.modifiers[:count]],
                "ctime": scene.frame_current_final,
                "mesh": got,
                "errors": [error_of(md) for md in main.evaluated_get(graph).modifiers[:count]],
            }
            if before:
                case["before"] = before
                main.animation_data_clear()
            if bind[1]:
                case["bind"] = bind[1]
            if sdef is not None:
                case["own"], case["target"], case["surfaces"] = matrix(main), target, bind[2]
            if largest and len(json.dumps(case)) > largest:
                continue
            out.append(case)
            used.add(name)
            if sdef is not None:
                used |= {target["bind"]["mesh"], target["now"]["mesh"]}
    used |= {o["mesh"] for o in objects.values() if o["mesh"]}
    main.modifiers.clear()
    doc = {
        "blender": bpy.app.version_string,
        "groups": GROUPS,
        "meshes": {name: {**ref.dump(meshes[name]), "mats": [m.name if m else None for m in meshes[name].materials]}
                   for name in sorted(used)},
        "collections": {"100": [2, 4]},
        "objects": objects,
        "cases": out,
    }
    with gzip.GzipFile(path, "wb", 9, mtime=0) as f:
        f.write(json.dumps(doc, separators=(",", ":")).encode())
    print(len(out), "cases")


def reference_times(path, sizes):
    out = {}
    for verts in sizes:
        n = int(math.sqrt(verts)) - 1
        cos, _, faces = ref.grid(n, n, 0.1, 1)
        # The first column is exactly where a mirror merges it.
        cos = [(0.0, *co[1:]) if i % (n + 1) == 0 else co for i, co in enumerate(cos)]
        me = ref.make("big", (cos, [], faces))
        ob = bpy.data.objects.new("Big", me)
        bpy.context.scene.collection.objects.link(ob)
        row = {}
        for kind, props in (
            ("MIRROR", {}),
            ("ARRAY", {}),
            ("ARRAY", {"use_merge_vertices": True}),
            ("WELD", {}),
            ("WELD", {"merge_threshold": 0.5}),
            ("TRIANGULATE", {}),
            ("SMOOTH", {"iterations": 5}),
            ("CAST", {}),
            ("SIMPLE_DEFORM", {}),
            ("DISPLACE", {}),
            ("EDGE_SPLIT", {}),
            ("BEVEL", {"limit_method": "NONE"}),
            ("SUBSURF", {"levels": 1}),
            ("SUBSURF", {"levels": 2}),
            ("SUBSURF", {"levels": 1, "use_limit_surface": False}),
        ):
            # These go through an edit mesh, which is timed by itself.
            if verts > 1_000_000 and (kind in ("TRIANGULATE", "EDGE_SPLIT", "BEVEL") or props.get("levels") == 2):
                continue
            if ONLY and kind not in ONLY:
                continue
            ob.modifiers.clear()
            md = ob.modifiers.new(kind, kind)
            settings_of(md, props)
            if kind == "SUBSURF":
                # The last one is left to the drawing code.
                settings_of(ob.modifiers.new("After", "EDGE_SPLIT"), {"use_edge_angle": False, "use_edge_sharp": False})
            best, first = 1e9, None
            for _ in range(3):
                ob.update_tag()
                me.update_tag()
                bpy.context.view_layer.update()
                evaluated = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
                best = min(best, evaluated.modifiers[0].execution_time)
                first = first or best
            name = " ".join([kind, *(f"{k}={v}" for k, v in props.items())])
            row[name] = best
            if kind == "SUBSURF":
                # Later ones find the tables of the first, as long as only the places change.
                row[name + " (first)"] = first
        if not ONLY or "WELD" in ONLY:
            # Vertices of their own for each face, as many files have it.
            n = int(math.sqrt(verts / 4)) - 1
            cos, _, faces = ref.grid(n, n, 0.1, 1)
            split = bpy.data.meshes.new("split")
            split.from_pydata([cos[v] for f in faces for v in f], [], [range(i, i + 4) for i in range(0, len(faces) * 4, 4)])
            ob.modifiers.clear()
            ob.data = split
            ob.modifiers.new("WELD", "WELD")
            best = 1e9
            for _ in range(3):
                ob.update_tag()
                split.update_tag()
                bpy.context.view_layer.update()
                evaluated = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
                best = min(best, evaluated.modifiers[0].execution_time)
            row["WELD of split faces"] = best
            ob.data = me
            bpy.data.meshes.remove(split)
        out[str(len(me.vertices))] = row
        print(verts, row)
        bpy.data.objects.remove(ob)
        bpy.data.meshes.remove(me)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)


def main():
    args = sys.argv[sys.argv.index("--") + 1 :]
    if args[0] == "all":
        reference_all(args[1], set(args[2].split(",")) if len(args) > 2 else None)
    elif args[0] == "some":
        reference_all(args[1], None, 3, 60_000)
    elif args[0] == "rig":
        reference_rig(args[1])
    elif args[0] == "times":
        reference_times(args[1], [int(a) for a in args[2:]] or [100_000])
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
