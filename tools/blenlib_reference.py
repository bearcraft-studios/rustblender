# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What Blender's own base library answers, as the oracle for ours.

Run inside Blender, in the background:

    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- math OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- trees OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- ngons OUT.blend
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- mesh FILE.blend OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- measures FILE.blend OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- validate OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- blend OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- delaunay OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- textures OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- booleans OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- timecodes OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- topology OUT.json FILE.blend...
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- curvefile OUT.blend
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- curves FILE.blend OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- legacyfile OUT.blend
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- legacy FILE.blend OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- text FONT.ttf OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- neighbors OUT.json
    blender -b --factory-startup --python-exit-code 1 --python blenlib_reference.py -- domains FILE.blend OUT.json

`math`: {"checks": {function: [[inputs...], [outputs...], ...]}}, every number one Blender's own
float, written with nine digits (enough to get the same float back). An empty output is "no answer".
The functions are named after the C functions mathutils calls.
`trees`: queries of mathutils' kd-tree and BVH tree on made-up points and triangles.
`ngons`: a file of meshes with awkward polygons, for `mesh`. Save it from a neutral folder, as the
docstring of make_test_blends.py says: Blender writes folder names into its files.
`mesh`: the normals and triangles of every mesh of a file, as the hexadecimal bytes of the arrays.
`measures`: areas, centres and smooth groups of the same meshes, and their faces turned around.
`validate`: meshes with broken numbers in them, before and after `Mesh.validate`.
`blend`: one picture laid over another in the video sequencer with each of its blend modes, once in
bytes and once in floats, as the hexadecimal bytes of the pixels.
`textures`: the noise, Voronoi, Gabor and white noise textures of node trees, as `math`.
`delaunay`: what mathutils' triangulation makes of points, edges and faces, for each kind of output.
`booleans`: shapes cut with each other by the Boolean modifier's exact solver.
`timecodes`: the length of a scene in the status bar, in each style.
`curvefile`: a file of curves of every type and setting, for `curves`; save it like `ngons`.
`curves`: their evaluated points with every attribute, directions, lengths and even places along them,
what their handles become when they follow from the points, and the curves turned around.
`legacyfile`: curve and surface objects with every setting, for `legacy`; save it like `ngons`.
`legacy`: the meshes they make, as hashes.
`neighbors`: what is near each point of a few sets.
`domains`: attributes of every type moved between the parts of the meshes of `ngons`.
`text`: text objects with the font of `make_test_font.py` and settings of all kinds, as splines.
`topology`: what uses what in the meshes of files, from the topology nodes of geometry nodes, and what
hiding in the paint modes passes on.
"""

import array as arrays
import json
import math
import random
import shutil
import struct
import sys
import tempfile

import bmesh
import bpy
import mathutils
from mathutils import Color, Euler, Matrix, Quaternion, Vector, bvhtree, geometry, kdtree

ORDERS = ["XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX"]
AXES = ["X", "Y", "Z", "-X", "-Y", "-Z"]


def num(x):
    """The shortest way to write a float of 32 bits (whole numbers as such)."""
    x = float(x)
    if math.isnan(x) or math.isinf(x):
        return None
    if x == int(x) and abs(x) < 1e7 and not (x == 0.0 and math.copysign(1.0, x) < 0.0):
        return int(x)
    return float("%.9g" % x)


def flat(x):
    if x is None:
        return []
    if isinstance(x, (bool, int, float)):
        return [num(x)]
    if isinstance(x, Matrix):
        # By column, as the matrices are in memory.
        return [num(v) for col in x.transposed() for v in col]
    if isinstance(x, (Vector, Quaternion, Euler, Color)):
        return [num(v) for v in x]
    return [n for v in x for n in flat(v)]


def single(x):
    """`x` as a float of 32 bits."""
    return Vector((x, 0.0))[0]


class Checks:
    def __init__(self):
        self.checks = {}
        self.rng = random.Random(530)

    def add(self, name, inputs, output):
        self.checks.setdefault(name, []).extend([flat(inputs), flat(output)])

    # Inputs: nothing special, small, large, whole numbers, zeros.
    def f(self):
        kind = self.rng.random()
        x = self.rng.uniform(-2.0, 2.0)
        if kind < 0.1:
            x = float(self.rng.randint(-2, 2))
        elif kind < 0.15:
            x *= 1e-4
        elif kind < 0.2:
            x *= 1e3
        return single(x)

    def v(self, n=3):
        return Vector([self.f() for _ in range(n)])

    def q(self):
        q = Quaternion([self.rng.uniform(-1.0, 1.0) for _ in range(4)])
        if self.rng.random() < 0.15:
            q = Quaternion([(1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, 1), (0.5, 0.5, 0.5, 0.5)][self.rng.randrange(4)])
        return q.normalized()

    def e(self, order="XYZ"):
        r = self.rng
        e = [r.uniform(-4.0, 4.0) for _ in range(3)]
        if r.random() < 0.2:
            e[1] = math.pi / 2 * r.choice([-1, 1])
        return Euler(e, order)

    def m4(self):
        m = Matrix.LocRotScale(self.v(), self.q(), Vector([self.f() or 1.0 for _ in range(3)]))
        if self.rng.random() < 0.3:
            # Sheared too.
            m = m @ Matrix.LocRotScale(None, self.q(), Vector((1.0, 0.5, 1.5)))
        return m


def math_checks():
    c = Checks()
    r = c.rng
    for i in range(24):
        a, b, p = c.v(), c.v(), c.v()
        a2, b2, p2 = c.v(2), c.v(2), c.v(2)
        t = single(r.random())
        c.add("normalize_vn", a, a.normalized())
        c.add("dot_vn_vn", [a, b], single(a.dot(b)))
        c.add("cross_v3_v3v3", [a, b], a.cross(b))
        c.add("interp_vn", [a, b, t], a.lerp(b, t))
        c.add("ortho_v3_v3", a, a.orthogonal())
        c.add("ortho_v2_v2", a2, a2.orthogonal())
        if a2.length > 0 and b2.length > 0:
            c.add("angle_signed_v2v2", [a2, b2], a2.angle_signed(b2))
        if a.length > 0 and b.length > 0:
            c.add("rotation_between_vecs_to_quat", [a, b], a.rotation_difference(b))
            c.add("reflect_v3_v3v3", [a, b], a.reflect(b))
        for track, up in [("X", "Y"), ("-Y", "Z"), ("Z", "X"), ("-Z", "Y"), ("Y", "X"), ("-X", "Z")][i % 2::2]:
            c.add("vec_to_quat", [a, AXES.index(track), "XYZ".index(up)], a.to_track_quat(track, up))

        q1, q2 = c.q(), c.q()
        c.add("quat_to_mat3", q1, q1.to_matrix())
        c.add("mul_qt_qtqt", [q1, q2], q1 @ q2)
        c.add("mul_qt_v3", [q1, a], q1 @ a)
        c.add("interp_qt_qtqt", [q1, q2, t], q1.slerp(q2, t))
        c.add("rotation_between_quats_to_quat", [q1, q2], q1.rotation_difference(q2))
        raw = Quaternion(c.v(4))
        c.add("normalize_qt", raw, raw.normalized())
        c.add("invert_qt", raw, raw.inverted())
        c.add("quat_to_expmap", q1, q1.to_exponential_map())
        for axis in "XYZ":
            swing, twist = q1.to_swing_twist(axis)
            c.add("quat_split_swing_and_twist", [q1, "XYZ".index(axis)], [twist, swing])
        qc = q1.copy()
        qc.make_compatible(q2)
        c.add("quat_to_compatible_quat", [q1, q2], qc)

        for k, order in enumerate(ORDERS):
            e = c.e(order)
            c.add("eulO_to_mat3", [list(e), k + 1], e.to_matrix())
            c.add("eulO_to_quat", [list(e), k + 1], e.to_quaternion())
            c.add("quat_to_eulO", [q1, k + 1], q1.to_euler(order))
            old = c.e(order)
            c.add("quat_to_compatible_eulO", [q1, list(old), k + 1], q1.to_euler(order, old))
            e2 = e.copy()
            e2.make_compatible(old)
            c.add("compatible_eul", [list(e), list(old)], e2)
            if i % 6 == k:
                e3 = e.copy()
                angle = c.f()
                e3.rotate_axis("XYZ"[i % 3], angle)
                c.add("rotate_eulO", [list(e), k + 1, i % 3, angle], e3)

        m1, m2 = c.m4(), c.m4()
        c.add("determinant_m4", m1, m1.determinant())
        c.add("determinant_m3", m1.to_3x3(), m1.to_3x3().determinant())
        c.add("invert_m4_adjoint", m1, m1.inverted(None))
        c.add("adjoint_m4_m4", m1, m1.adjugated())
        c.add("mat4_to_quat", m1, m1.to_quaternion())
        c.add("mat4_to_size", m1, m1.to_scale())
        loc, rot, size = m1.decompose()
        c.add("mat4_decompose", m1, [loc, rot, size])
        for k, order in enumerate(ORDERS):
            c.add("mat4_to_eulO", [m1, k + 1], m1.to_euler(order))
        c.add("interp_m4_m4m4", [m1, m2, t], m1.lerp(m2, t))

        # Geometry.
        tri = [c.v(), c.v(), c.v()]
        tri2 = [c.v(2), c.v(2), c.v(2)]
        quad2 = [Vector((-1, -1)), Vector((1, -1.2)), Vector((1.1, 1)), Vector((-0.9, 1.3))]
        c.add("area_tri_v3", tri, geometry.area_tri(*tri))
        c.add("volume_tetrahedron_v3", [tri, p], geometry.volume_tetrahedron(*tri, p))
        c.add("normal_poly_v3", tri + [p], geometry.normal(*tri, p))
        poly = [c.v() for _ in range(5)]
        c.add("normal_poly_v3", poly, geometry.normal(*poly))
        c.add("closest_on_tri_to_point_v3", [p, tri], geometry.closest_point_on_tri(p, *tri))
        c.add("isect_point_tri_v3", [p, tri], geometry.intersect_point_tri(p, *tri))
        c.add("isect_point_tri_v2", [p2, tri2], geometry.intersect_point_tri_2d(p2, *tri2))
        c.add("isect_point_quad_v2", [p2, quad2], geometry.intersect_point_quad_2d(p2, *quad2))
        c.add("closest_to_line_v3", [p, a, b], geometry.intersect_point_line(p, a, b))
        c.add("closest_to_line_segment_v3", [p, a, b], geometry.intersect_point_line_segment(p, a, b))
        hit = geometry.intersect_line_line(a, b, p, tri[0])
        c.add("isect_line_line_v3", [a, b, p, tri[0]], hit)
        c.add("isect_seg_seg_v2_point", [a2, b2, p2, tri2[0]], geometry.intersect_line_line_2d(a2, b2, p2, tri2[0]))
        c.add("isect_line_plane_v3", [a, b, p, tri[0]], geometry.intersect_line_plane(a, b, p, tri[0]))
        co, no = geometry.intersect_plane_plane(a, b, p, tri[0])
        c.add("isect_plane_plane_v3", [a, b, p, tri[0]], [] if co is None else [co, no])
        radius = abs(c.f()) + 0.1
        c.add("isect_line_sphere_v3", [a, b, p * 0.3, radius], [x for x in geometry.intersect_line_sphere(a, b, p * 0.3, radius, False) if x])
        c.add("isect_line_sphere_v2", [a2, b2, p2, radius], [x for x in geometry.intersect_line_sphere_2d(a2, b2, p2, radius, False) if x])
        if b.length > 0:
            c.add("dist_signed_to_plane_v3", [a, p, b], geometry.distance_point_to_plane(a, p, b))
        c.add("isect_tri_tri_v2", [tri2, a2, b2, p2], geometry.intersect_tri_tri_2d(*tri2, a2, b2, p2))
        tri3 = [c.v(), c.v(), c.v()]
        c.add("transform_point_by_tri_v3", [p, tri, tri3], geometry.barycentric_transform(p, *tri, *tri3))
        direction = (tri[0] + tri[1] + tri[2]) / 3 - p
        c.add("isect_ray_tri", [tri, direction, p], geometry.intersect_ray_tri(*tri, direction, p, True))

        col = Color([r.random() if i else 0.0 for _ in range(3)])
        c.add("rgb_to_hsv", col, col.hsv)
        col2 = Color((0, 0, 0))
        hsv = Vector([r.random() for _ in range(3)])
        col2.hsv = hsv
        c.add("hsv_to_rgb", hsv, col2)

    from bpy_extras.io_utils import axis_conversion
    for fa in AXES:
        for ua in AXES:
            for fb in AXES[:3]:
                for ub in AXES:
                    if fa[-1] != ua[-1] and fb[-1] != ub[-1]:
                        m = axis_conversion(fa, ua, fb, ub)
                        c.add("mat3_from_axis_conversion", [AXES.index(x) for x in (fa, ua, fb, ub)], m)
    function_nodes(c)
    planar_checks(c)
    names = {}
    for name in ["Bone.L", "Bone.R.001", "l_arm", "R-leg", "ArmLeft", "LEFTarm", "legright.004", "Bone", "L", "x.l.12",
                 "left", "leftover", "upright", "Rightmost", "a.Left.b", "eyeLid.R", "BONE_RIGHT", "Left Right"]:
        names[name] = [bpy.utils.flip_name(name), bpy.utils.flip_name(name, strip_digits=True)]
    return {"checks": c.checks, "flip_side_name": names}


def function_nodes(c):
    """Functions only node trees reach: each is run on the points of a mesh."""
    n = 24
    me = bpy.data.meshes.new("points")
    me.from_pydata([c.v() for _ in range(n)], [], [])
    ob = bpy.data.objects.new("points", me)
    bpy.context.scene.collection.objects.link(ob)
    mats = [c.m4() for _ in range(n)]
    mats2, points = [c.m4() for _ in range(n)], [c.v() for _ in range(n)]
    for name, values in [("m", mats), ("m2", mats2)]:
        attr = me.attributes.new(name, "FLOAT4X4", "POINT")
        attr.data.foreach_set("value", [v for m in values for col in m.transposed() for v in col])
    attr = me.attributes.new("v", "FLOAT_VECTOR", "POINT")
    attr.data.foreach_set("vector", [x for p in points for x in p])
    ids = [c.rng.randrange(-1000, 100000) for _ in range(n)]
    attr = me.attributes.new("id", "INT", "POINT")
    for a, i in zip(attr.data, ids):
        a.value = i

    def run(make, data_type):
        tree = bpy.data.node_groups.new("t", "GeometryNodeTree")
        tree.interface.new_socket("G", in_out="INPUT", socket_type="NodeSocketGeometry")
        tree.interface.new_socket("G", in_out="OUTPUT", socket_type="NodeSocketGeometry")
        nodes, links = tree.nodes, tree.links
        gin, gout = nodes.new("NodeGroupInput"), nodes.new("NodeGroupOutput")
        store = nodes.new("GeometryNodeStoreNamedAttribute")
        store.data_type, store.domain = data_type, "POINT"
        store.inputs["Name"].default_value = "out"
        links.new(gin.outputs[0], store.inputs["Geometry"])
        links.new(store.outputs[0], gout.inputs[0])

        def named(name, kind):
            node = nodes.new("GeometryNodeInputNamedAttribute")
            node.data_type = kind
            node.inputs["Name"].default_value = name
            return next(s for s in node.outputs if s.enabled and s.name == "Attribute")

        links.new(make(nodes, links, named), next(s for s in store.inputs if s.enabled and s.name == "Value"))
        mod = ob.modifiers.new("n", "NODES")
        mod.node_group = tree
        dg = bpy.context.evaluated_depsgraph_get()
        out = ob.evaluated_get(dg).data.attributes["out"].data
        width = {"FLOAT4X4": 16, "FLOAT_VECTOR": 3, "FLOAT": 1}[data_type]
        values = [0.0] * (n * width)
        out.foreach_get("vector" if data_type == "FLOAT_VECTOR" else "value", values)
        ob.modifiers.remove(mod)
        return [values[i:i + width] for i in range(0, n * width, width)]

    def invert(nodes, links, named):
        node = nodes.new("FunctionNodeInvertMatrix")
        links.new(named("m", "FLOAT4X4"), node.inputs[0])
        return node.outputs[0]

    for m, got in zip(mats, run(invert, "FLOAT4X4")):
        c.add("invert_m4_m4", m, got)

    def two(node_type, first, second):
        def make(nodes, links, named):
            node = nodes.new(node_type)
            links.new(named(*first), node.inputs[0])
            links.new(named(*second), node.inputs[1])
            return node.outputs[0]
        return make

    m_attr, v_attr = ("m", "FLOAT4X4"), ("v", "FLOAT_VECTOR")
    for m, m2, got in zip(mats, mats2, run(two("FunctionNodeMatrixMultiply", m_attr, ("m2", "FLOAT4X4")), "FLOAT4X4")):
        c.add("mul_m4_m4m4", [m, m2], got)
    for name, node_type in [("mul_m4_v3", "FunctionNodeTransformPoint"), ("mul_mat3_m4_v3", "FunctionNodeTransformDirection")]:
        for m, p, got in zip(mats, points, run(two(node_type, v_attr, m_attr), "FLOAT_VECTOR")):
            c.add(name, [m, p], got)

    def random_value(kind, seed):
        def make(nodes, links, named):
            node = nodes.new("FunctionNodeRandomValue")
            node.data_type = kind
            links.new(named("id", "INT"), node.inputs["ID"])
            node.inputs["Seed"].default_value = seed
            for s in node.inputs:
                if s.enabled and s.name == "Min":
                    s.default_value = 0.0 if kind == "FLOAT" else (0.0, 0.0, 0.0)
                if s.enabled and s.name == "Max":
                    s.default_value = 1.0 if kind == "FLOAT" else (1.0, 1.0, 1.0)
            return next(s for s in node.outputs if s.enabled)
        return make

    for seed in (0, 7, -3):
        for i, got in zip(ids, run(random_value("FLOAT", seed), "FLOAT")):
            c.add("hash_to_float", [seed, i], got)
        for i, got in zip(ids, run(random_value("FLOAT_VECTOR", seed), "FLOAT_VECTOR")):
            c.add("hash_to_float3", [seed, i], got)

    def separate(which):
        def make(nodes, links, named):
            node = nodes.new("FunctionNodeSeparateTransform")
            links.new(named("m", "FLOAT4X4"), node.inputs[0])
            return node.outputs[which]
        return make

    for m, got in zip(mats, run(separate(2), "FLOAT_VECTOR")):
        c.add("math::to_scale", m, got)

    # `BLI_array_randomize`: which vertices "select random" picks for a seed and a ratio.
    grid = bpy.data.meshes.new("grid")
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=15, y_segments=15, size=1.0)
    bm.to_mesh(grid)
    bm.free()
    og = bpy.data.objects.new("grid", grid)
    bpy.context.scene.collection.objects.link(og)
    bpy.context.view_layer.objects.active = og
    for seed in (0, 1, 42, 100000):
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_mode(type="VERT")
        bpy.ops.mesh.select_all(action="DESELECT")
        bpy.ops.mesh.select_random(ratio=0.5, seed=seed)
        bpy.ops.object.mode_set(mode="OBJECT")
        c.add("array_randomize", [seed, 0.5, len(grid.vertices)], [v.select for v in grid.vertices])

    # `BLI_rng_new_srandom`: random vertex weights, the seed made from the object's name.
    group = og.vertex_groups.new(name="w")
    group.add(range(len(grid.vertices)), 1.0, "REPLACE")
    mod = og.modifiers.new("w", "VERTEX_WEIGHT_EDIT")
    mod.vertex_group, mod.falloff_type = "w", "RANDOM"
    for name in ("grid", "Alpha", "x.001"):
        og.name = name
        og.update_tag()
        grid.update_tag()
        ev = og.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        c.add("rng_srandom", list(name.encode()), [v.groups[0].weight for v in ev.vertices][:32])


def hexed(items, name, width, kind="f"):
    import array as arrays
    a = arrays.array(kind, [0]) * (len(items) * width)
    items.foreach_get(name, a)
    return a.tobytes().hex()


def fnv(numbers):
    """A hash of whole numbers (or of the bits of floats), where the numbers themselves would fill the file."""
    h = 0xcbf29ce484222325
    for n in numbers:
        h = ((h ^ (n & 0xffffffff)) * 0x100000001b3) & 0xffffffffffffffff
    return "%016x" % h


def measure_checks(path):
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    out = {}
    for me in list(bpy.data.meshes):
        me = me.copy()
        name = me.name.rsplit(".", 1)[0]
        groups = [me.calc_smooth_groups(),
                  me.calc_smooth_groups(use_bitflags=True),
                  me.calc_smooth_groups(use_bitflags=True, use_boundary_vertices_for_bitflags=True)]
        got = {
            "area": hexed(me.polygons, "area", 1),
            "center": hexed(me.polygons, "center", 3),
            "smooth_groups": [[list(g), n] for g, n in groups],
            "centers": {},
        }
        # Where the object goes when its origin moves to a centre.
        for what, settings in {"median": ("ORIGIN_GEOMETRY", "MEDIAN"), "surface": ("ORIGIN_CENTER_OF_MASS", "MEDIAN"),
                               "volume": ("ORIGIN_CENTER_OF_VOLUME", "MEDIAN")}.items():
            copy = me.copy()
            ob = bpy.data.objects.new("measured", copy)
            bpy.context.scene.collection.objects.link(ob)
            with bpy.context.temp_override(selected_editable_objects=[ob], selected_objects=[ob], object=ob, active_object=ob):
                bpy.ops.object.origin_set(type=settings[0], center=settings[1])
            got["centers"][what] = flat(ob.location)
            bpy.data.objects.remove(ob)
            bpy.data.meshes.remove(copy)
        corner = me.attributes.new("number", "INT", "CORNER")
        corner.data.foreach_set("value", range(len(me.loops)))
        me.flip_normals()
        got["flipped"] = [hexed(me.loops, "vertex_index", 1, "i"), hexed(me.loops, "edge_index", 1, "i"),
                          hexed(me.attributes["number"].data, "value", 1, "i")]
        out[name] = got
    return {"meshes": out}


def validate_checks():
    r = random.Random(534)
    cases = []

    def state(me):
        def read(items, name, width):
            a = [0] * (len(items) * width)
            items.foreach_get(name, a)
            return a
        return {"edges": read(me.edges, "vertices", 2), "corner_verts": read(me.loops, "vertex_index", 1),
                "corner_edges": read(me.loops, "edge_index", 1),
                "faces": read(me.polygons, "loop_start", 1) + [len(me.loops)],
                "number": [read(me.attributes[d].data, "value", 1) for d in DOMAINS[1:]]}

    for case in range(60):
        me = bpy.data.meshes.new("broken")
        w, h = r.randint(1, 5), r.randint(1, 4)
        faces = [[y * (w + 1) + x, y * (w + 1) + x + 1, y * (w + 1) + x + w + 2, y * (w + 1) + x + w + 1]
                 for y in range(h) for x in range(w)]
        faces = [f if r.random() < 0.7 else f[:3] for f in faces]
        for f in list(faces):
            if r.random() < 0.15:
                # The same one again, turned.
                k = r.randrange(len(f))
                faces.append((f[k:] + f[:k])[::r.choice([1, -1])])
        count = (w + 1) * (h + 1)
        me.from_pydata([(i % (w + 1), i // (w + 1), 0) for i in range(count)], [(0, 1), (count - 1, 0)], faces)
        for domain, size in zip(DOMAINS[1:], (len(me.edges), len(me.polygons), len(me.loops))):
            me.attributes.new(domain, "INT", domain).data.foreach_set("value", range(size))
        for items, name, width in ((me.loops, "vertex_index", 1), (me.loops, "edge_index", 1), (me.edges, "vertices", 2)):
            a = [0] * (len(items) * width)
            items.foreach_get(name, a)
            for _ in range(r.choice([0, 0, 1, 2, 4])):
                a[r.randrange(len(a))] = r.choice([0, 1, count - 1, r.randrange(count), count + 3, -1])
            items.foreach_set(name, a)
        before = state(me)
        changed = me.validate()
        cases.append({"verts": count, "before": before, "changed": changed, "after": state(me)})
        bpy.data.meshes.remove(me)
    return {"cases": cases}


def planar_checks(c):
    """Convex hulls and packed boxes."""
    r = random.Random(532)
    for count in [1, 2, 3, 4, 5, 8, 13, 20, 31, 60, 250]:
        for spread in ("even", "round", "grid", "line"):
            if spread == "even":
                points = [(r.uniform(-1, 1), r.uniform(-1, 1)) for _ in range(count)]
            elif spread == "round":
                turns = sorted(r.uniform(0, 2 * math.pi) for _ in range(count))
                points = [(math.cos(a) * 2 + 1, math.sin(a)) for a in turns]
            elif spread == "grid":
                # Many at the same height, some twice (where the order of those is known).
                points = [(r.randint(-3, 3) / 2, r.randint(-3, 3) / 2) for _ in range(count)]
                points = points if count <= 32 else sorted(set(points))
            else:
                points = [(x, x * 0.3 + 1) for x in (r.uniform(-1, 1) for _ in range(count))]
            points = [Vector(p) for p in points]
            c.add("convexhull_2d", points, geometry.convex_hull_2d(points))
            c.add("convexhull_aabb_fit_points_2d", points, geometry.box_fit_2d(points))
    for count in [1, 2, 3, 5, 9, 20, 50, 130]:
        for kind in range(3):
            sizes = [(single(r.uniform(0.1, 1)), single(r.uniform(0.1, 1))) for _ in range(count)]
            if kind == 1:
                # Heights that meet, and no two boxes with the same area.
                sizes = [(0.1 + i / 64, r.choice([0.25, 0.5])) for i in range(count)]
                sizes = [(w, h) for i, (w, h) in enumerate(sizes) if w * h not in [a * b for a, b in sizes[:i]]]
            elif kind == 2:
                sizes = [(w, w * r.uniform(0.02, 0.2)) for w, _ in sizes]
            sizes = [(single(w), single(h)) for w, h in sizes]
            boxes = [[0.0, 0.0, w, h] for w, h in sizes]
            total = geometry.box_pack_2d(boxes)
            c.add("box_pack_2d", sizes, [total, [b[:2] for b in boxes]])

    def blob(count, x, y, size, rough):
        turns = [2 * math.pi * (i + r.uniform(-0.3, 0.3)) / count for i in range(count)]
        sizes = [size * (1 - rough * r.random()) for _ in turns]
        return [(x + s * math.cos(a), y + s * math.sin(a)) for a, s in zip(turns, sizes)]

    def fill(outlines, tilt=None):
        outlines = [[tilt @ Vector((*p, 0)) if tilt else Vector(p) for p in o] for o in outlines]
        triangles = geometry.tessellate_polygon(outlines)
        c.add("scanfill", [tilt is not None, len(outlines), [len(o) for o in outlines], outlines], [list(t) for t in triangles])

    for count in (3, 4, 5, 9, 30, 150):
        for rough in (0.0, 0.5, 0.95):
            fill([blob(count, 0, 0, 1, rough)])
            fill([blob(count, 0, 0, 1, rough)], Euler((r.uniform(-3, 3), r.uniform(-3, 3), 1)).to_matrix())
            # With holes, and beside another one.
            fill([blob(count, 0, 0, 2, rough * 0.4), blob(5, 0.4, 0.1, 0.3, 0.4), blob(8, -0.5, 0, 0.3, 0.1),
                  blob(6, 5, 1, 1, 0.5), blob(3, 5, 1, 0.2, 0)])
    # Crossing themselves and each other.
    for count in (4, 6, 12, 40):
        fill([[(r.uniform(-1, 1), r.uniform(-1, 1)) for _ in range(count)]])
        fill([blob(count, 0, 0, 1, 0.3), blob(count, 0.5, 0.2, 1, 0.3)])
    # Many points at the same height.
    fill([[(x, (x % 2) * 0.5) for x in range(9)] + [(8, 2), (4, 1.5), (0, 2)]])
    fill([[(0, 0), (1, 0), (2, 0), (3, 0), (3, 1), (2, 1), (1, 1), (0, 1)]])


def tree_checks():
    """Points and triangles come from a generator the test runs too: see `lcg` there."""
    state = 1

    def lcg(steps):
        nonlocal state
        state = (state * 1664525 + 1013904223) & 0xFFFFFFFF
        return ((state >> 8) % steps) / steps

    out = {"kdtree": [], "bvhtree": [], "overlap": []}
    for count, steps in [(1, 64), (2, 64), (500, 8), (3000, 1 << 20), (5000, 32)]:
        state = count
        pts = [Vector([lcg(steps) for _ in range(3)]) for _ in range(count)]
        tree = kdtree.KDTree(count)
        for i, p in enumerate(pts):
            tree.insert(p, i)
        tree.balance()
        queries = []
        for _ in range(40):
            q = Vector([lcg(97) for _ in range(3)])
            _, index, dist = tree.find(q)
            near = [[i, num(single(d))] for _, i, d in tree.find_n(q, 7)]
            within = sorted([i, num(single(d))] for _, i, d in tree.find_range(q, 0.11))
            queries.append({"nearest": [index, num(single(dist))], "n": near, "range": within})
        out["kdtree"].append({"count": count, "steps": steps, "queries": queries})

    def triangles(count, size):
        co, tris = [], []
        for i in range(count):
            at = Vector([lcg(1 << 16) for _ in range(3)])
            co += [at + Vector([lcg(1 << 16) * size for _ in range(3)]) for _ in range(3)]
            tris.append((3 * i, 3 * i + 1, 3 * i + 2))
        return co, tris

    for count, size in [(1, 0.5), (10, 0.5), (700, 0.2), (4000, 0.06)]:
        state = count
        co, tris = triangles(count, size)
        tree = bvhtree.BVHTree.FromPolygons(co, tris, all_triangles=True)
        rays, nearest = [], []
        for _ in range(60):
            at = Vector([lcg(1009) for _ in range(3)])
            to = Vector([lcg(1009) for _ in range(3)])
            hit = tree.ray_cast(at - (to - at) * 2, to - at)
            rays.append([] if hit[0] is None else [hit[2], flat([hit[0], hit[1], hit[3]])])
            got = tree.find_nearest(at)
            nearest.append([got[2], flat([got[0], got[1], got[3]])])
        out["bvhtree"].append({"count": count, "size": size, "rays": rays, "nearest": nearest})
        if count > 1:
            co2, tris2 = triangles(count // 2, size)
            other = bvhtree.BVHTree.FromPolygons(co2, tris2, all_triangles=True)
            out["overlap"].append({"count": count, "size": size, "pairs": [list(p) for p in tree.overlap(other)],
                                   "self": [list(p) for p in tree.overlap(tree)]})
    return out


def ngon_file(path):
    """Polygons of every awkward kind: random stars, combs, spirals, with corners in line and corners
    on one spot, lying flat and at an angle, and the two kinds of quads."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rng = random.Random(7)
    verts, faces = [], []

    def add(points, m):
        start = len(verts)
        verts.extend(m @ Vector((x, y, 0.0)) for x, y in points)
        faces.append(list(range(start, start + len(points))))

    for i in range(120):
        m = Matrix.LocRotScale(Vector((rng.uniform(-5, 5), rng.uniform(-5, 5), rng.uniform(-5, 5))),
                               Euler([rng.uniform(-4, 4) if i % 3 else 0.0 for _ in range(3)]), None)
        n = rng.choice([3, 4, 5, 6, 7, 9, 12, 20, 33, 64])
        kind = i % 6
        if kind == 0:
            pts = [(math.cos(k / n * math.tau) * rng.uniform(0.2, 1), math.sin(k / n * math.tau) * rng.uniform(0.2, 1))
                   for k in range(n)]
        elif kind == 1:
            pts = [(math.cos(k / n * math.tau), math.sin(k / n * math.tau)) for k in range(n)]
        elif kind == 2:
            teeth = max(2, n // 4)
            pts = [(k * 0.5, 1.0 if k % 2 else 0.1) for k in range(teeth * 2)] + [(teeth, -0.5), (0.0, -0.5)]
        elif kind == 3:
            turns = [(math.cos(k * 0.6) * (0.2 + k * 0.1), math.sin(k * 0.6) * (0.2 + k * 0.1)) for k in range(n)]
            inner = [(x * 0.8, y * 0.8) for x, y in reversed(turns)]
            pts = turns + inner
        elif kind == 4:
            pts = [(k * 0.25, 0.0) for k in range(n)] + [(n * 0.25 - 0.25, 1.0), (0.0, 1.0)]
        else:
            pts = [(rng.randint(-2, 2) * 0.5, rng.randint(-2, 2) * 0.5) for _ in range(n)]
        add(pts, m)
    me = bpy.data.meshes.new("ngons")
    me.from_pydata(verts, [], faces)
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("ngons", me))

    # Subdivided bumpy shapes: vertices of one face far apart in memory.
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=3, radius=1.0)
    for v in bm.verts:
        v.co *= 1.0 + 0.2 * math.sin(v.co.x * 7) * math.cos(v.co.y * 5)
    me = bpy.data.meshes.new("bumpy")
    bm.to_mesh(me)
    bm.free()
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("bumpy", me))

    # Enough faces for Blender to make the edges on many threads, the vertices in no order.
    n = 34
    order = list(range((n + 1) * (n + 1)))
    rng.shuffle(order)
    verts = [None] * len(order)
    for i, at in enumerate(order):
        x, y = i % (n + 1), i // (n + 1)
        verts[at] = (x * 0.1, y * 0.1, round(math.sin(x * 0.5) * math.cos(y * 0.3), 3))
    faces = [[order[k] for k in (i + i // n, i + i // n + 1, i + i // n + n + 2, i + i // n + n + 1)] for i in range(n * n)]
    rng.shuffle(faces)
    me = bpy.data.meshes.new("shuffled")
    me.from_pydata(verts, [], faces)
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("shuffled", me))

    # Loose vertices, faces back to back, wire.
    me = bpy.data.meshes.new("odd")
    me.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0.2), (0, 1, 0), (3, 4, 12), (0, 0, 0)], [(0, 4)],
                   [(0, 1, 2, 3), (3, 2, 1, 0)])
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("odd", me))
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)


DOMAINS = ["POINT", "EDGE", "FACE", "CORNER"]


def domain_checks(me):
    """Attribute values stored on one domain and read on another, by a node tree. What is stored is
    made from the element's number; the test makes the same."""
    ob = next(o for o in bpy.data.objects if o.data == me)
    sizes = [len(me.vertices), len(me.edges), len(me.polygons), len(me.loops)]
    kinds = {
        "FLOAT_VECTOR": ("vector", 3, lambda i: ((i * 7) % 11 / 3, i * 0.37, -i)),
        "INT": ("value", 1, lambda i: ((i * i) % 17 - 5,)),
        "BOOLEAN": ("value", 1, lambda i: ((i * 5) % 7 < 4,)),
    }
    for domain, size in zip(DOMAINS, sizes):
        for kind, (prop, _, value) in kinds.items():
            attr = me.attributes.new(f"{kind}_{domain}", kind, domain)
            attr.data.foreach_set(prop, [x for i in range(size) for x in value(i)])
    out = {}
    for kind, (prop, width, _) in kinds.items():
        for source in DOMAINS:
            for target, size in zip(DOMAINS, sizes):
                if source == target:
                    continue
                tree = bpy.data.node_groups.new("t", "GeometryNodeTree")
                tree.interface.new_socket("G", in_out="INPUT", socket_type="NodeSocketGeometry")
                tree.interface.new_socket("G", in_out="OUTPUT", socket_type="NodeSocketGeometry")
                nodes, links = tree.nodes, tree.links
                gin, gout = nodes.new("NodeGroupInput"), nodes.new("NodeGroupOutput")
                store = nodes.new("GeometryNodeStoreNamedAttribute")
                store.data_type, store.domain = kind, target
                store.inputs["Name"].default_value = "out"
                node = nodes.new("GeometryNodeInputNamedAttribute")
                node.data_type = kind
                node.inputs["Name"].default_value = f"{kind}_{source}"
                links.new(gin.outputs[0], store.inputs["Geometry"])
                links.new(store.outputs[0], gout.inputs[0])
                links.new(next(s for s in node.outputs if s.enabled and s.name == "Attribute"),
                          next(s for s in store.inputs if s.enabled and s.name == "Value"))
                mod = ob.modifiers.new("n", "NODES")
                mod.node_group = tree
                data = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.attributes["out"].data
                values = [0] * (size * width)
                data.foreach_get(prop, values)
                ob.modifiers.remove(mod)
                out[f"{kind} {source} {target}"] = [num(v) if kind != "BOOLEAN" else int(v) for v in values]
    return out


def every_type_checks(path):
    """Attributes of all types moved from each domain to each other one. What is stored is made from the element's
    number; the test makes the same. Only hashes of what they become."""
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)

    def single(i, k):
        return (i * 7 + k * k * 5 + k * i * 3) % 23 / 3 - 3.5

    def turn(i):
        q = [single(i, k) for k in range(4)]
        length = math.sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
        return [x / length for x in q]

    values = {
        "BOOLEAN": lambda i: [i * 5 % 7 < 4], "INT8": lambda i: [i * i * 3 % 251 - 125],
        "INT16_2D": lambda i: [(i * 7919 + k * 3331) % 60001 - 30000 for k in range(2)],
        "INT": lambda i: [i * 104729 % 1999993 - 999999],
        "INT32_2D": lambda i: [(i * 1500450271 + k * 32452843) % 2000000011 - 1000000005 for k in range(2)],
        "FLOAT": lambda i: [single(i, 0)], "FLOAT2": lambda i: [single(i, k) for k in range(2)],
        "FLOAT_VECTOR": lambda i: [single(i, k) for k in range(3)],
        "FLOAT4X4": lambda i: [single(i, k) if k % 4 < 3 else float(k == 15) for k in range(16)],
        "BYTE_COLOR": lambda i: [(i * 37 + k * 11) % 256 / 255 for k in range(4)],
        "FLOAT_COLOR": lambda i: [single(i, k) for k in range(4)], "QUATERNION": turn,
    }
    out = {}
    for name in ("bumpy", "odd"):
        me = bpy.data.meshes[name]
        ob = next(o for o in bpy.data.objects if o.data == me)
        sizes = dict(zip(DOMAINS, [len(me.vertices), len(me.edges), len(me.polygons), len(me.loops)]))
        for kind, value in values.items():
            prop = {"FLOAT_VECTOR": "vector", "FLOAT2": "vector", "BYTE_COLOR": "color_srgb", "FLOAT_COLOR": "color"}
            prop = prop.get(kind, "value")
            for source, target in [(a, b) for a in DOMAINS for b in DOMAINS if a != b]:
                a = me.attributes.new("moved", kind, source)
                a.data.foreach_set(prop, [x for i in range(sizes[source]) for x in value(i)])
                me.attributes.active = a
                with bpy.context.temp_override(object=ob, active_object=ob):
                    bpy.ops.geometry.attribute_convert(mode="GENERIC", domain=target, data_type=kind)
                a = me.attributes["moved"]
                assert (a.domain, a.data_type) == (target, kind)
                got = [0 if "INT" in kind or kind == "BOOLEAN" else 0.0] * (sizes[target] * len(value(0)))
                a.data.foreach_get(prop, got)
                if kind == "BYTE_COLOR":
                    got = [round(x * 255) for x in got]
                elif "FLOAT" in kind or kind == "QUATERNION":
                    got = struct.unpack(f"<{len(got)}I", struct.pack(f"<{len(got)}f", *got))
                out[f"{name} {kind} {source} {target}"] = [len(got), fnv(int(x) for x in got)]
                me.attributes.remove(a)
    return {"moved": out}


def neighbor_checks():
    """What geometry nodes find near each point of a few sets: the nearest other one, the cluster each is in, and
    which are left when points are merged. The test makes the same points."""
    out = {}
    for name, (count, distance, place) in {
        "scattered": (20000, 0.4, lambda i, k: (i * 7919 + k * k * 31 + k * i * 104729) % 20011 / 997),
        "grid": (32000, 0.3, lambda i, k: [i % 40, i // 40 % 40, i // 1600][k] * 0.25),
        "heaps": (12000, 0.05, lambda i, k: i * (k + 3) % 60 * 1.5 + i * i * (k + 7) % 977 / 1954),
        "line": (9000, 0.011, lambda i, k: 0.5 if k else i * 37 % 4500 / 100),
        "one place": (300, 0.1, lambda i, k: 2.0),
        "few": (40, 3.0, lambda i, k: (i * i * 13 + k * 29) % 41 / 4),
        "many": (600000, 0.3, lambda i, k: [i % 1000 * 0.25, i // 1000 * 0.25, i * 7919 % 11 / 40][k]),
    }.items():
        me = bpy.data.meshes.new(name)
        me.from_pydata([[place(i, k) for k in range(3)] for i in range(count)], [], [])
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        tree = bpy.data.node_groups.new("n", "GeometryNodeTree")
        for way in ("INPUT", "OUTPUT"):
            tree.interface.new_socket("Geometry", in_out=way, socket_type="NodeSocketGeometry")
        nodes, links = tree.nodes, tree.links
        last = nodes.new("NodeGroupInput").outputs[0]
        to_points = nodes.new("GeometryNodeMeshToPoints")
        links.new(last, to_points.inputs["Mesh"])
        last = to_points.outputs[0]
        cluster = nodes.new("GeometryNodeClusterByDistance")
        next(s for s in cluster.inputs if s.name == "Distance").default_value = distance
        index = nodes.new("GeometryNodeInputIndex")
        values = {"index": index.outputs[0], "nearest": nodes.new("GeometryNodeIndexOfNearest").outputs["Index"],
                  "cluster": cluster.outputs[0]}
        for key, value in values.items():
            store = nodes.new("GeometryNodeStoreNamedAttribute")
            store.data_type, store.inputs["Name"].default_value = "INT", key
            links.new(last, store.inputs["Geometry"])
            links.new(value, next(s for s in store.inputs if s.enabled and s.name == "Value"))
            last = store.outputs[0]
        merge, set_id = nodes.new("GeometryNodeMergeByDistance"), nodes.new("GeometryNodeSetID")
        links.new(last, set_id.inputs["Geometry"])
        links.new(index.outputs[0], set_id.inputs["ID"])
        links.new(set_id.outputs[0], merge.inputs["Geometry"])
        next(s for s in merge.inputs if s.name == "Distance").default_value = distance
        links.new(merge.outputs[0], nodes.new("NodeGroupOutput").inputs[0])

        def ints(key):
            geometry = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).evaluated_geometry()
            return read(geometry.pointcloud, key)

        ob.modifiers.new("n", "NODES").node_group = tree
        bpy.context.view_layer.update()
        left = sorted(ints("id"))
        links.new(last, next(n for n in nodes if n.bl_idname == "NodeGroupOutput").inputs[0])
        bpy.context.view_layer.update()
        out[name] = {"distance": num(distance), "nearest": digest(ints("nearest")), "cluster": digest(ints("cluster")), "left": digest(left)}
        bpy.data.objects.remove(ob)
    return {"points": out}


def mesh_checks(path):
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    out = {}
    for me in list(bpy.data.meshes):
        def array(items, name, width, kind="f"):
            import array as arrays
            a = arrays.array(kind, [0]) * (len(items) * width)
            items.foreach_get(name, a)
            return a.tobytes().hex()

        # "BEAUTY" triangles, through the same code as the Triangulate modifier.
        bm = bmesh.new()
        bm.from_mesh(me)
        bm.faces.ensure_lookup_table()
        origin = {v.index: v.index for v in bm.verts}
        beauty = []
        for face in [f for f in bm.faces if len(f.verts) > 4]:
            index = face.index
            made = bmesh.ops.triangulate(bm, faces=[face], quad_method="FIXED", ngon_method="BEAUTY")
            beauty.append([index, [[origin[v.index] for v in f.verts] for f in made["faces"]]])
        bm.free()
        out[me.name] = {
            "face_normals": array(me.polygon_normals, "vector", 3),
            "vert_normals": array(me.vertex_normals, "vector", 3),
            "corner_normals": array(me.corner_normals, "vector", 3),
            "corner_tris": array(me.loop_triangles, "loops", 3, "i"),
            "beauty": beauty if me.name == "ngons" else [],
        }
        if me.name in ("bumpy", "odd"):
            out[me.name]["domains"] = domain_checks(me)
    return {"meshes": out}


def blend_checks():
    """Pictures of 16 by 8 pixels; the mode is named as the function of `math_color_blend_inline.cc`."""
    import array as arrays

    names = {
        "ADD": "add", "SUBTRACT": "sub", "MULTIPLY": "mul", "DARKEN": "darken", "LIGHTEN": "lighten",
        "BURN": "burn", "LINEAR_BURN": "linearburn", "SCREEN": "screen", "DODGE": "dodge",
        "OVERLAY": "overlay", "SOFT_LIGHT": "softlight", "HARD_LIGHT": "hardlight", "PIN_LIGHT": "pinlight",
        "LINEAR_LIGHT": "linearlight", "VIVID_LIGHT": "vividlight", "COLOR": "color", "HUE": "hue",
        "SATURATION": "saturation", "VALUE": "luminosity", "DIFFERENCE": "difference", "EXCLUSION": "exclusion",
    }
    w, h = 16, 8
    r = random.Random(531)
    scene = bpy.context.scene
    render, view = scene.render, scene.view_settings
    render.resolution_x, render.resolution_y, render.resolution_percentage = w, h, 100
    render.dither_intensity = 0.0
    render.film_transparent = True
    view.view_transform, view.look = "Standard", "None"
    folder = tempfile.mkdtemp(prefix="blendercraft-blend-")
    out = {}

    def numbers(kind, alpha):
        if kind == "byte":
            edges = [0, 1, 64, 127, 128, 129, 254, 255]
            c = [r.choice(edges) if r.random() < 0.4 else r.randrange(256) for _ in range(4)]
            c[3] = c[3] if alpha else 255
            return [x / 255.0 for x in c]
        edges = [0.0, 0.25, 0.5, 1.0, 1.0, 2.0]
        c = [r.choice(edges) if r.random() < 0.3 else r.uniform(0.0, 1.5) for _ in range(4)]
        c[3] = min(c[3], 1.0) if alpha else 1.0
        return c

    for kind in ("byte", "float"):
        is_float = kind == "float"
        scene.sequencer_colorspace_settings.name = "Linear Rec.709" if is_float else "sRGB"
        settings = render.image_settings
        settings.file_format = "OPEN_EXR" if is_float else "PNG"
        settings.color_mode, settings.color_depth = "RGBA", "32" if is_float else "8"
        ext = "exr" if is_float else "png"

        def picture(name, alpha):
            image = bpy.data.images.new(name, w, h, alpha=True, float_buffer=is_float)
            if is_float:
                image.alpha_mode = "PREMUL"
            image.pixels.foreach_set(arrays.array("f", [x for _ in range(w * h) for x in numbers(kind, alpha)]))
            path = f"{folder}/{name}.{ext}"
            image.filepath_raw, image.file_format = path, "OPEN_EXR" if is_float else "PNG"
            image.save()
            return path

        def pixels(path):
            image = bpy.data.images.load(path, check_existing=False)
            got = arrays.array("f", [0.0]) * (w * h * 4)
            image.pixels.foreach_get(got)
            bpy.data.images.remove(image)
            if is_float:
                return got.tobytes()
            return bytes(round(x * 255.0) for x in got)

        under, over = picture(f"{kind}_under", False), picture(f"{kind}_over", True)
        strips = scene.sequence_editor_create().strips
        while strips:
            strips.remove(strips[0])
        below = strips.new_image("below", under, 1, scene.frame_current)
        above = strips.new_image("above", over, 2, scene.frame_current)

        def rendered(name):
            render.filepath = f"{folder}/{kind}_{name}.{ext}"
            bpy.ops.render.render(write_still=True)
            return pixels(render.filepath)

        # The way through the sequencer and the files keeps every picture.
        above.mute = True
        assert rendered("alone") == pixels(under), "the way through the sequencer changes pixels"
        above.mute = False
        # Strips laid over others add, subtract and multiply in ways of their own; colour mix doesn't.
        mix = strips.new_effect("mix", "COLORMIX", 3, scene.frame_current, input1=below, input2=above)
        out[kind] = {"under": pixels(under).hex(), "over": pixels(over).hex(), "modes": {}}
        for mode, function in names.items():
            mix.blend_effect = mode
            out[kind]["modes"][function] = rendered(mode).hex()
    shutil.rmtree(folder)
    return {"size": [w, h], "pictures": out}


def delaunay_checks():
    r = random.Random(533)
    cases = []

    def spot():
        return (single(r.uniform(-1, 1)), single(r.uniform(-1, 1)))

    def ring(count, x, y, size, turn=1):
        a = [2 * math.pi * turn * i / count for i in range(count)]
        return [(single(x + size * math.cos(t)), single(y + size * math.sin(t))) for t in a]

    def case(name, verts, edges, faces, epsilon=1e-5):
        verts = [[num(single(x)) for x in v] for v in verts]
        answers = []
        for output in range(8):
            co, edge, face, vert_orig, edge_orig, face_orig = geometry.delaunay_2d_cdt(
                [Vector(v) for v in verts], edges, faces, output, epsilon, True)
            answers.append([flat(co), [list(e) for e in edge], face, vert_orig, edge_orig, face_orig])
        cases.append({"name": name, "verts": verts, "edges": edges, "faces": faces, "epsilon": num(single(epsilon)),
                      "answers": answers})

    case("one point", [(0.5, 0.25)], [], [])
    case("a line", [(i / 4, i / 2) for i in range(5)], [[0, 4], [3, 1]], [])
    case("a square twice", ring(4, 0, 0, 1) * 2, [], [[0, 1, 2, 3], [4, 5, 6, 7]])
    case("clockwise", ring(5, 0, 0, 1), [], [[4, 3, 2, 1, 0]])
    case("a star over itself", ring(5, 0, 0, 1, 2), [], [[0, 1, 2, 3, 4]])
    case("rings", ring(9, 0, 0, 1) + ring(7, 0.1, 0, 0.6) + ring(5, 0, 0.1, 0.2), [],
         [list(range(9)), list(range(9, 16)), list(range(16, 21))])
    case("rings the other way", ring(9, 0, 0, 1) + ring(7, 0.1, 0, 0.6) + ring(5, 0, 0.1, 0.2), [],
         [list(range(9)), list(range(15, 8, -1)), list(range(16, 21))])
    case("overlapping", ring(6, 0, 0, 1) + ring(8, 1, 0.2, 0.9) + ring(3, 0.5, -0.5, 1), [[0, 10]],
         [list(range(6)), list(range(6, 14)), [14, 15, 16]])
    case("side by side", [(x, y) for y in range(4) for x in range(4)], [],
         [[y * 4 + x, y * 4 + x + 1, y * 4 + x + 5, y * 4 + x + 4] for y in range(3) for x in range(3)])
    case("a figure of eight", [(0, 0), (2, 2), (2, 0), (0, 2)], [], [[0, 1, 2, 3]])
    case("nearly on an edge", [(0, 0), (2, 0), (1, 1e-6), (1, 2), (1, -1)], [[0, 1], [3, 4]], [], 1e-4)
    case("wrong numbers", ring(4, 0, 0, 1), [[0, 9], [-1, 2]], [[0, 1, 2, 7], [0, 1]])
    for count in (3, 8, 30, 100):
        case(f"{count} points", [spot() for _ in range(count)], [], [])
        grid = [(r.randint(0, 6), r.randint(0, 6)) for _ in range(count)]
        pairs = [[r.randrange(count), r.randrange(count)] for _ in range(count // 3)]
        case(f"{count} on a grid, with edges", grid, pairs, [])
        case(f"{count} with edges", [spot() for _ in range(count)], pairs, [])
    for count in (4, 12):
        polygons = [ring(r.randint(3, 8), *spot(), r.uniform(0.1, 1)) for _ in range(count)]
        faces, at = [], 0
        for p in polygons:
            faces.append(list(range(at, at + len(p))) if r.random() < 0.7 else list(range(at + len(p) - 1, at - 1, -1)))
            at += len(p)
        case(f"{count} polygons", [v for p in polygons for v in p], [], faces)
    return {"cases": cases}


def texture_checks():
    c = Checks()
    r = c.rng
    n = 10
    me = bpy.data.meshes.new("points")
    me.from_pydata([(0, 0, 0)] * n, [], [])
    ob = bpy.data.objects.new("points", me)
    bpy.context.scene.collection.objects.link(ob)
    places = [tuple(single(r.uniform(-3, 3)) for _ in range(4)) for _ in range(n - 3)]
    # On the corner of a cell, far away, and so far that the noise repeats.
    places += [(1.0, -2.0, 0.0, 3.0), (1234.5, -777.25, 99.0, -4321.0), (2.5e6, -1.5e6, 3.0e6, 1.0e6)]
    me.attributes.new("v", "FLOAT_VECTOR", "POINT").data.foreach_set("vector", [x for p in places for x in p[:3]])
    me.attributes.new("w", "FLOAT", "POINT").data.foreach_set("value", [p[3] for p in places])

    def run(node_type, settings, inputs, outputs):
        """The outputs (name, width) of a texture node at every place."""
        tree = bpy.data.node_groups.new("t", "GeometryNodeTree")
        tree.interface.new_socket("G", in_out="INPUT", socket_type="NodeSocketGeometry")
        tree.interface.new_socket("G", in_out="OUTPUT", socket_type="NodeSocketGeometry")
        nodes, links = tree.nodes, tree.links
        texture = nodes.new(node_type)
        for name, value in settings.items():
            setattr(texture, name, value)

        def named(name, kind):
            node = nodes.new("GeometryNodeInputNamedAttribute")
            node.data_type = kind
            node.inputs["Name"].default_value = name
            return next(s for s in node.outputs if s.enabled and s.name == "Attribute")

        for s in texture.inputs:
            if s.enabled and s.name == "Vector":
                links.new(named("v", "FLOAT_VECTOR"), s)
            elif s.enabled and s.name == "W":
                links.new(named("w", "FLOAT"), s)
            elif s.enabled and s.name in inputs:
                s.default_value = inputs[s.name]
        last = nodes.new("NodeGroupInput").outputs[0]
        for i, (name, width) in enumerate(outputs):
            store = nodes.new("GeometryNodeStoreNamedAttribute")
            store.data_type, store.domain = "FLOAT" if width == 1 else "FLOAT_VECTOR", "POINT"
            store.inputs["Name"].default_value = f"out{i}"
            links.new(last, store.inputs["Geometry"])
            links.new(next(s for s in texture.outputs if s.enabled and s.name == name),
                      next(s for s in store.inputs if s.enabled and s.name == "Value"))
            last = store.outputs[0]
        links.new(last, nodes.new("NodeGroupOutput").inputs[0])
        mod = ob.modifiers.new("n", "NODES")
        mod.node_group = tree
        attributes = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.attributes
        rows = [[] for _ in range(n)]
        for i, (name, width) in enumerate(outputs):
            values = [0.0] * (n * width)
            attributes[f"out{i}"].data.foreach_get("value" if width == 1 else "vector", values)
            for k, row in enumerate(rows):
                row.extend(values[k * width:(k + 1) * width])
        ob.modifiers.remove(mod)
        bpy.data.node_groups.remove(tree)
        return rows

    def coordinates(place, dimensions):
        return [place[3]] if dimensions == 1 else place[:dimensions]

    def pick(names):
        return {name: single(r.choice(values) if isinstance(values, list) else r.uniform(*values))
                for name, values in names.items()}

    kinds = ["MULTIFRACTAL", "FBM", "HYBRID_MULTIFRACTAL", "RIDGED_MULTIFRACTAL", "HETERO_TERRAIN"]
    for dimensions in range(1, 5):
        for kind in range(5):
            for normalize in ((True, False) if kinds[kind] == "FBM" else (False,)):
                inputs = pick({"Scale": (0.5, 6), "Detail": [0.0, 2.0, 3.6, 5.25], "Roughness": (0.2, 0.9),
                               "Lacunarity": (1.5, 3), "Offset": (0, 1), "Gain": (0.5, 3), "Distortion": [0.0, 0.7, 2.5]})
                got = run("ShaderNodeTexNoise",
                          {"noise_dimensions": f"{dimensions}D", "noise_type": kinds[kind], "normalize": normalize},
                          inputs, [("Color", 3)])
                for place, answer in zip(places, got):
                    values = [inputs[k] for k in ("Scale", "Detail", "Roughness", "Lacunarity", "Offset", "Gain", "Distortion")]
                    c.add("noise_texture", [dimensions, kind, normalize, values, coordinates(place, dimensions)], answer)
        got = run("ShaderNodeTexWhiteNoise", {"noise_dimensions": f"{dimensions}D"}, {}, [("Color", 3)])
        for place, answer in zip(places, got):
            c.add("white_noise", [dimensions, coordinates(place, dimensions)], answer)

    features = ["F1", "F2", "SMOOTH_F1", "DISTANCE_TO_EDGE", "N_SPHERE_RADIUS"]
    metrics = ["EUCLIDEAN", "MANHATTAN", "CHEBYCHEV", "MINKOWSKI"]
    for dimensions in range(1, 5):
        for feature in range(5):
            for metric in range(4 if feature < 3 and dimensions > 1 else 1):
                normalize = bool(r.randrange(2)) and feature != 4
                inputs = pick({"Scale": (0.5, 6), "Detail": [0.0, 0.0, 1.0, 2.4], "Roughness": (0.2, 0.9),
                               "Lacunarity": (1.5, 3), "Smoothness": (0.1, 1), "Exponent": [0.5, 1.5, 4.0],
                               "Randomness": [0.0, 0.4, 1.0, 1.0]})
                outputs = [("Distance", 1), ("Color", 3)]
                outputs += ([("Position", 3)] if dimensions > 1 else []) + ([("W", 1)] if dimensions in (1, 4) else [])
                outputs = {3: [("Distance", 1)], 4: [("Radius", 1)]}.get(feature, outputs)
                settings = {"voronoi_dimensions": f"{dimensions}D", "feature": features[feature], "normalize": normalize}
                if feature < 3 and dimensions > 1:
                    settings["distance"] = metrics[metric]
                got = run("ShaderNodeTexVoronoi", settings, inputs, outputs)
                for place, answer in zip(places, got):
                    values = [inputs[k] for k in ("Scale", "Detail", "Roughness", "Lacunarity", "Smoothness", "Exponent", "Randomness")]
                    c.add("voronoi_" + features[feature].lower(),
                          [dimensions, feature, metric, normalize, values, coordinates(place, dimensions)], answer)

    for kind in ("2D", "3D"):
        for _ in range(3):
            inputs = pick({"Scale": (0.5, 4), "Frequency": (0.5, 5), "Anisotropy": [0.0, 0.6, 1.0]})
            turn = [single(r.uniform(-3, 3)) for _ in range(1 if kind == "2D" else 3)]
            inputs["Orientation"] = turn[0] if kind == "2D" else turn
            got = run("ShaderNodeTexGabor", {"gabor_type": kind}, inputs, [("Value", 1), ("Phase", 1), ("Intensity", 1)])
            for place, answer in zip(places, got):
                values = [inputs[k] for k in ("Scale", "Frequency", "Anisotropy")]
                c.add("gabor_" + kind.lower(), [values, turn, place[:len(turn) + (kind == "2D")]], answer)
    return {"checks": c.checks}


def boolean_checks():
    r = random.Random(535)
    cases = []

    def shape(kind, size=1.0, at=(0, 0, 0), turn=None, segments=8):
        bm = bmesh.new()
        if kind == "cube":
            bmesh.ops.create_cube(bm, size=2 * size)
        elif kind == "grid":
            bmesh.ops.create_grid(bm, x_segments=segments, y_segments=segments, size=size)
        elif kind == "ball":
            bmesh.ops.create_icosphere(bm, subdivisions=2, radius=size)
        elif kind == "globe":
            bmesh.ops.create_uvsphere(bm, u_segments=segments, v_segments=segments // 2, radius=size)
        else:
            bmesh.ops.create_cone(bm, cap_ends=True, segments=segments, radius1=size,
                                  radius2={"cylinder": size, "cone": 0.0}[kind], depth=2 * size)
        m = Matrix.LocRotScale(Vector(at), Euler(turn) if turn else None, None)
        verts = [list(m @ v.co) for v in bm.verts]
        faces = [[v.index for v in f.verts] for f in bm.faces]
        bm.free()
        return verts, faces

    def together(*shapes):
        verts, faces = [], []
        for v, f in shapes:
            faces += [[i + len(verts) for i in face] for face in f]
            verts += v
        return verts, faces

    def case(name, shapes, operations=("INTERSECT", "UNION", "DIFFERENCE"), self=False, hole_tolerant=False):
        objects, verts, faces, edges, inputs = [], 1, 0, 1, []
        collection = bpy.data.collections.new("operands")
        bpy.context.scene.collection.children.link(collection)
        for i, (v, f, *matrix) in enumerate(shapes):
            me = bpy.data.meshes.new("shape")
            me.from_pydata(v, [], f)
            # Where the vertices, faces and edges of the result come from.
            me.attributes.new("number", "INT", "POINT").data.foreach_set("value", range(verts, verts + len(v)))
            me.attributes.new("face", "INT", "FACE").data.foreach_set("value", range(faces, faces + len(me.polygons)))
            me.attributes.new("edge", "INT", "EDGE").data.foreach_set("value", range(edges, edges + len(me.edges)))
            verts, faces, edges = verts + len(v), faces + len(me.polygons), edges + len(me.edges)
            corners = [0] * len(me.loops)
            me.loops.foreach_get("edge_index", corners)
            ob = bpy.data.objects.new(f"shape{i}", me)
            if matrix:
                ob.matrix_world = matrix[0]
            (collection if i else bpy.context.scene.collection).objects.link(ob)
            bpy.context.view_layer.update()
            inputs.append({"verts": hexed(me.vertices, "co", 3), "faces": f, "corner_edges": corners, "edges": len(me.edges),
                           "transform": flat(ob.matrix_world)})
            objects.append(ob)
        mod = objects[0].modifiers.new("b", "BOOLEAN")
        mod.solver, mod.operand_type, mod.collection = "EXACT", "COLLECTION", collection
        mod.use_self, mod.use_hole_tolerant = self, hole_tolerant
        answers = {}
        for operation in operations:
            mod.operation = operation
            me = objects[0].evaluated_get(bpy.context.evaluated_depsgraph_get()).data
            answers[operation] = {
                "verts": hexed(me.vertices, "co", 3),
                "numbers": [a.value for a in me.attributes["number"].data] if me.vertices else [],
                "faces": [list(p.vertices) for p in me.polygons],
                "from": [a.value for a in me.attributes["face"].data] if me.polygons else [],
                "edges": [[*sorted(e.vertices), a.value] for e, a in zip(me.edges, me.attributes["edge"].data)]
                if me.edges else [],
            }
        cases.append({"name": name, "shapes": inputs, "self": self, "hole_tolerant": hole_tolerant, "answers": answers})
        for ob in objects:
            bpy.data.meshes.remove(ob.data)
        bpy.data.collections.remove(collection)

    turned = lambda: [single(r.uniform(-3, 3)) for _ in range(3)]
    place = lambda size: [single(r.uniform(-size, size)) for _ in range(3)]
    cube = shape("cube")
    case("cubes at the corner", [cube, shape("cube", at=(1, 1, 1))])
    case("cubes side by side", [cube, shape("cube", at=(2, 0, 0))])
    case("a cube half beside", [cube, shape("cube", at=(2, 1, 0))])
    case("a cube on a cube", [cube, shape("cube", 0.5, (0, 0, 1.5))])
    case("a cube let into a cube", [cube, shape("cube", 0.5, (0, 0, 0.5))])
    case("a step", [cube, shape("cube", at=(1, 0, 0.5))])
    case("the same cube", [cube, cube])
    case("the same cube twice", [cube, cube, cube])
    case("a cube within", [cube, shape("cube", 0.5)])
    case("a cube around", [cube, shape("cube", 2)])
    case("cubes apart", [cube, shape("cube", at=(4, 0, 0))])
    case("cubes within cubes", [cube, shape("cube", 0.75), shape("cube", 0.5), shape("cube", 0.25)])
    case("a hole", [cube, shape("cylinder", 0.5, segments=12)])
    case("a hole through the top only", [cube, shape("cylinder", 0.5, (0, 0, 1), segments=12)])
    case("three crossing", [shape("cylinder", 0.6, turn=t, segments=10) for t in [(0, 0, 0), (1.5707963, 0, 0), (0, 1.5707963, 0)]])
    case("balls", [shape("ball"), shape("ball", at=(0.7, 0.3, 0.1))])
    case("a globe and a cone", [shape("globe", segments=16), shape("cone", at=(0.2, 0.1, 0.4), segments=7)])
    case("a cube with a ball out", [cube, shape("ball", 1.2)])
    case("cubes over each other in one", [together(cube, shape("cube", at=(0.5, 0.5, 0.5))), shape("cube", 0.7, (1, 0, 0))], self=True)
    case("the same without self", [together(cube, shape("cube", at=(0.5, 0.5, 0.5))), shape("cube", 0.7, (1, 0, 0))])
    case("only itself", [together(cube, shape("cube", at=(0.5, 0.5, 0.5)))], ("UNION",), self=True)
    case("a plane", [cube, shape("grid", 2, segments=1)])
    case("a plane, holes allowed", [cube, shape("grid", 2, segments=1)], hole_tolerant=True)
    case("a cube without a side", [(cube[0], cube[1][1:]), shape("cube", at=(0.5, 0.25, 0.75))])
    case("a cube without a side, holes allowed", [(cube[0], cube[1][1:]), shape("cube", at=(0.5, 0.25, 0.75))], hole_tolerant=True)
    case("cut grids", [shape("grid", segments=4), shape("grid", turn=(1, 0.5, 0.2), segments=3)])
    case("inside out", [cube, (shape("cube", at=(1, 1, 1))[0], [f[::-1] for f in cube[1]])])
    star = [(math.cos(i * math.pi / 5) * (1 if i % 2 else 0.4), math.sin(i * math.pi / 5) * (1 if i % 2 else 0.4)) for i in range(10)]
    prism = ([[x, y, z] for z in (-1, 1) for x, y in star],
             [list(range(9, -1, -1)), list(range(10, 20))] + [[i, (i + 1) % 10, (i + 1) % 10 + 10, i + 10] for i in range(10)])
    case("a star", [prism, shape("cube", 0.6, turn=(0.3, 0.4, 0.5))])
    case("a star along an axis", [prism, shape("cube", 0.6)])
    quarter = math.pi / 2
    for name, m in {"turned": Matrix.LocRotScale(Vector((1, 1, 1)), Euler((quarter, 0, 2 * quarter)), None),
                    "stretched": Matrix.LocRotScale(Vector((0.5, 0, 0)), Euler((0.2, 0.3, 0.4)), Vector((1, 2, 0.5))),
                    "mirrored": Matrix.LocRotScale(Vector((1, 0.5, 0.25)), None, Vector((-1, 1, 1)))}.items():
        case("a cube " + name, [cube, (*shape("cube"), m)])
        case("a ball " + name, [cube, (*shape("ball"), m), (*shape("cone"), m)])
    for i in range(24):
        kinds = [r.choice(["cube", "cylinder", "cone", "globe", "ball"]) for _ in range(r.choice([2, 2, 2, 3]))]
        shapes = [shape(k, single(r.uniform(0.6, 1.3)), place(0.8), turned() if r.random() < 0.8 else None, r.choice([6, 8, 13]))
                  for k in kinds]
        case(f"{i}: " + ", ".join(kinds), shapes, (["INTERSECT", "UNION", "DIFFERENCE"][i % 3],))
    return {"cases": cases}


def timecode_checks():
    r = random.Random(536)
    scene, view = bpy.context.scene, bpy.context.preferences.view
    view.show_statusbar_scene_duration, view.show_statusbar_stats = True, False
    cases = []
    for style in ["MINIMAL", "SMPTE", "SMPTE_COMPACT", "MILLISECONDS", "SECONDS_ONLY"]:
        view.timecode_style = style
        for i in range(80):
            fps, base = r.choice([(24, 1.0), (24, 1.001), (25, 1.0), (30, 1.001), (60, 1.0), (1, 1.0), (120, 1.0), (7, 0.9)])
            scene.render.fps, scene.render.fps_base = fps, base
            frames = r.choice([1, fps, 60 * fps - 1, 60 * fps, r.randint(1, 500), r.randint(1, 20000), r.randint(1, 1048574)])
            scene.frame_start, scene.frame_end = 0, frames - 1
            text = bpy.data.screens[0].statusbar_info()
            cases.append([style, frames, fps, num(scene.render.fps_base), text.split("Duration: ")[1].split(" (")[0]])
    return {"cases": cases}


KINDS = ["BOOLEAN", "INT8", "INT16_2D", "INT", "INT32_2D", "FLOAT", "FLOAT2", "FLOAT_VECTOR", "FLOAT4X4",
         "BYTE_COLOR", "FLOAT_COLOR", "QUATERNION"]


def curve_file(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    r = random.Random(538)
    for name, types, sizes in [
            ("catmull_rom", ["CATMULL_ROM"], [1, 2, 3, 4, 7, 2, 3, 4, 6]), ("poly", ["POLY"], [1, 2, 3, 5, 4, 2]),
            ("bezier", ["BEZIER"], [1, 2, 3, 4, 6, 2, 3, 5, 2]),
            ("nurbs", ["NURBS"], [1, 2, 3, 4, 5, 6, 7, 9, 12, 6, 9, 5, 8, 6, 4, 10, 12, 6]),
            ("mixed", ["CATMULL_ROM", "POLY", "BEZIER", "NURBS"], [4, 5, 3, 6, 2, 7, 5, 8, 4, 4, 3, 6]),
    ]:
        cu = bpy.data.hair_curves.new(name)
        cu.add_curves(sizes)
        for i in range(len(sizes)):
            cu.set_types(type=types[i % len(types)], indices=[i])
        n, points = len(sizes), sum(sizes)

        def add(attribute, kind, domain, values):
            a = cu.attributes.get(attribute) or cu.attributes.new(attribute, kind, domain)
            if hasattr(values[0], "__len__"):
                values = [x for v in values for x in v]
            a.data.foreach_set({"FLOAT_VECTOR": "vector", "FLOAT2": "vector", "BYTE_COLOR": "color_srgb",
                                "FLOAT_COLOR": "color"}.get(kind, "value"), values)

        def vectors(size, width=3):
            return [[r.uniform(-size, size) for _ in range(width)] for _ in range(points)]

        places = vectors(2.0)
        for i in range(1, points):
            # Some points on the one before them, and some straight on.
            if r.random() < 0.08:
                places[i] = places[i - 1]
            elif r.random() < 0.1 and i > 1:
                places[i] = [2 * a - b for a, b in zip(places[i - 1], places[i - 2])]
        add("position", "FLOAT_VECTOR", "POINT", places)
        add("cyclic", "BOOLEAN", "CURVE", [r.random() < 0.4 for _ in range(n)])
        add("resolution", "INT", "CURVE", [r.choice([1, 2, 3, 5, 12]) for _ in range(n)])
        add("normal_mode", "INT8", "CURVE", [r.choice([0, 0, 1, 2]) for _ in range(n)])
        add("tilt", "FLOAT", "POINT", [r.choice([0.0, r.uniform(-3, 3)]) for _ in range(points)])
        add("radius", "FLOAT", "POINT", [r.uniform(0, 0.5) for _ in range(points)])
        add("custom_normal", "FLOAT_VECTOR", "POINT", vectors(1.0))
        if "BEZIER" in types:
            add("handle_left", "FLOAT_VECTOR", "POINT", [[a + b for a, b in zip(*p)] for p in zip(places, vectors(1.0))])
            add("handle_right", "FLOAT_VECTOR", "POINT", [[a + b for a, b in zip(*p)] for p in zip(places, vectors(1.0))])
            for side in ("left", "right"):
                add("handle_type_" + side, "INT8", "POINT", [r.choice([0, 1, 2, 2, 3]) for _ in range(points)])
        if "NURBS" in types:
            add("nurbs_order", "INT8", "CURVE", [r.choice([2, 3, 4, 4, 5]) for _ in range(n)])
            add("knots_mode", "INT8", "CURVE", [r.randrange(4) for _ in range(n)])
            if name == "nurbs":
                add("nurbs_weight", "FLOAT", "POINT", [r.uniform(0.2, 2.0) for _ in range(points)])
        for kind in KINDS:
            values = {"BOOLEAN": lambda: r.random() < 0.5, "INT8": lambda: r.randint(-100, 100),
                      "INT16_2D": lambda: [r.randint(-9000, 9000) for _ in range(2)], "INT": lambda: r.randint(-99999, 99999),
                      "INT32_2D": lambda: [r.randint(-99999, 99999) for _ in range(2)], "FLOAT": lambda: r.uniform(-9, 9),
                      "FLOAT2": lambda: [r.uniform(-9, 9) for _ in range(2)],
                      "FLOAT_VECTOR": lambda: [r.uniform(-9, 9) for _ in range(3)],
                      "FLOAT4X4": lambda: [x for c in Matrix.LocRotScale(
                          Vector([r.uniform(-3, 3) for _ in range(3)]), Euler([r.uniform(-3, 3) for _ in range(3)]),
                          Vector([r.uniform(0.2, 3) for _ in range(3)])).transposed() for x in c],
                      "BYTE_COLOR": lambda: [r.random() for _ in range(4)], "FLOAT_COLOR": lambda: [r.random() for _ in range(4)],
                      "QUATERNION": lambda: list(Euler([r.uniform(-3, 3) for _ in range(3)]).to_quaternion())}[kind]
            add("a_" + kind.lower(), kind, "POINT", [values() for _ in range(points)])
        ob = bpy.data.objects.new(name, cu)
        bpy.context.scene.collection.objects.link(ob)
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)


def read(geometry, name):
    """The values of an attribute: whole numbers, or the hexadecimal bytes of floats."""
    a = geometry.attributes[name]
    member, width, kind = {
        "BOOLEAN": ("value", 1, "b"), "INT8": ("value", 1, "i"), "INT16_2D": ("value", 2, "i"), "INT": ("value", 1, "i"),
        "INT32_2D": ("value", 2, "i"), "FLOAT": ("value", 1, "f"), "FLOAT2": ("vector", 2, "f"),
        "FLOAT_VECTOR": ("vector", 3, "f"), "FLOAT4X4": ("value", 16, "f"), "BYTE_COLOR": ("color_srgb", 4, "f"),
        "FLOAT_COLOR": ("color", 4, "f"), "QUATERNION": ("value", 4, "f")}[a.data_type]
    values = arrays.array(kind, [0]) * (len(a.data) * width)
    a.data.foreach_get(member, values)
    if kind == "f":
        return values.tobytes().hex()
    return list(values)


def digest(values):
    if isinstance(values, str):
        values = arrays.array("I", bytes.fromhex(values))
    return [len(values), fnv(values)]


def mesh_digest(me):
    def ints(items, name, width=1):
        a = arrays.array("i", [0]) * (len(items) * width)
        items.foreach_get(name, a)
        return digest(a)
    return {"edges": ints(me.edges, "vertices", 2), "faces": ints(me.polygons, "loop_start"),
            "corner_verts": ints(me.loops, "vertex_index"), "corner_edges": ints(me.loops, "edge_index"),
            "attributes": {a.name: [a.domain, *digest(read(me, a.name))] for a in me.attributes
                           if a.name[0] != "." and a.data_type != "FLOAT4X4"}}


def curve_checks(path):
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)

    def run(ob, build):
        tree = bpy.data.node_groups.new("c", "GeometryNodeTree")
        for way in ("INPUT", "OUTPUT"):
            tree.interface.new_socket("Geometry", in_out=way, socket_type="NodeSocketGeometry")
        nodes, links = tree.nodes, tree.links

        def store(last, name, kind, domain, value):
            node = nodes.new("GeometryNodeStoreNamedAttribute")
            node.data_type, node.domain = kind, domain
            node.inputs["Name"].default_value = name
            links.new(last, node.inputs["Geometry"])
            links.new(value, next(i for i in node.inputs if i.enabled and i.name == "Value"))
            return node.outputs[0]

        links.new(build(nodes, links, nodes.new("NodeGroupInput").outputs[0], store), nodes.new("NodeGroupOutput").inputs[0])
        ob.modifiers.clear()
        ob.modifiers.new("n", "NODES").node_group = tree
        bpy.context.view_layer.update()
        return ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).evaluated_geometry()

    def evaluated(nodes, links, last, store):
        node = nodes.new("GeometryNodeCurveToPoints")
        node.mode = "EVALUATED"
        links.new(last, node.inputs[0])
        last = store(node.outputs["Points"], "tangent", "FLOAT_VECTOR", "POINT", node.outputs["Tangent"])
        return store(last, "normal", "FLOAT_VECTOR", "POINT", node.outputs["Normal"])

    def even(nodes, links, last, store):
        length = nodes.new("GeometryNodeSplineLength")
        last = store(last, "length", "FLOAT", "CURVE", length.outputs["Length"])
        node = nodes.new("GeometryNodeResampleCurve")
        links.new(last, node.inputs["Curve"])
        node.inputs["Count"].default_value = 7
        return node.outputs[0]

    def handles(kind):
        def build(nodes, links, last, store):
            node = nodes.new("GeometryNodeCurveSetHandles")
            node.handle_type, node.mode = kind, {"LEFT", "RIGHT"}
            links.new(last, node.inputs["Curve"])
            return node.outputs[0]
        return build

    def turned(nodes, links, last, store):
        node = nodes.new("GeometryNodeReverseCurve")
        links.new(last, node.inputs["Curve"])
        return node.outputs[0]

    def swept(profile, caps, scaled, miter):
        def build(nodes, links, last, store):
            node = nodes.new("GeometryNodeCurveToMesh")
            links.new(last, node.inputs["Curve"])
            node.inputs["Fill Caps"].default_value = caps
            if profile:
                info = nodes.new("GeometryNodeObjectInfo")
                info.inputs["Object"].default_value = bpy.data.objects["profile " + profile]
                links.new(info.outputs["Geometry"], node.inputs["Profile Curve"])
            if scaled:
                radius = nodes.new("GeometryNodeInputNamedAttribute")
                radius.data_type, radius.inputs["Name"].default_value = "FLOAT", "radius"
                links.new(radius.outputs["Attribute"], node.inputs["Scale"])
            if miter:
                node.inputs["Miter Scale"].default_value, node.inputs["Miter Scale Limit"].default_value = True, miter
            return node.outputs[0]
        return build

    out = {}
    objects = list(bpy.data.objects)
    for ob in objects:
        # Without the modifiers the others get here.
        bpy.context.scene.collection.objects.link(bpy.data.objects.new("profile " + ob.name, ob.data))
    for ob in objects:
        # (The geometry goes with the set it is in, so that is kept.)
        geometry = run(ob, evaluated)
        got = {"evaluated": {name: read(geometry.pointcloud, name) for name in
                             ["position", "tangent", "normal", "radius"] + ["a_" + k.lower() for k in KINDS]}}
        geometry = run(ob, even)
        got["even"] = {name: read(geometry.curves, name) for name in ("position", "length", "radius")}
        if "handle_left" in ob.data.attributes:
            for kind in ("AUTO", "VECTOR", "ALIGN"):
                geometry = run(ob, handles(kind))
                got["handles_" + kind.lower()] = {name: read(geometry.curves, name) for name in ("handle_left", "handle_right")}
        geometry = run(ob, turned)
        got["turned"] = {a.name: read(geometry.curves, a.name) for a in geometry.curves.attributes if a.domain == "POINT"}
        got["meshes"] = []
        for settings in [(None, False, False, None), ("poly", False, False, None), ("bezier", True, True, None),
                         ("catmull_rom", True, False, 2.0), ("mixed", False, True, 3.2)]:
            geometry = run(ob, swept(*settings))
            got["meshes"].append([*settings, mesh_digest(geometry.mesh)])
        out[ob.name] = got
    return {"curves": out}


def legacy_file(path):
    """Curve and surface objects with every setting that shapes their meshes."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    r = random.Random(539)

    def linked(name, data):
        ob = bpy.data.objects.new(name, data)
        bpy.context.scene.collection.objects.link(ob)
        return ob

    def pick(usual, low, high):
        return usual if r.random() < 0.5 else r.uniform(low, high)

    def spline(cu, kind, count, size, middle=(0, 0, 0), round_about=False):
        """One with points anywhere, or around the middle."""
        sp = cu.splines.new(kind)
        points = sp.bezier_points if kind == "BEZIER" else sp.points
        points.add(count - 1)
        turn = r.choice([-1, 1]) * 2 * math.pi / count
        for i, p in enumerate(points):
            at = [size * math.cos(i * turn), size * math.sin(i * turn), r.uniform(-size, size) / 3] if round_about else [
                r.uniform(-size, size) for _ in range(3)]
            at = [a + m for a, m in zip(at, middle)]
            if i and r.random() < 0.06:
                at = list(points[i - 1].co)[:3]
            elif i > 1 and r.random() < 0.08:
                at = [2 * b - c for b, c in zip(points[i - 1].co[:3], points[i - 2].co[:3])]
            p.radius, p.tilt = pick(1.0, 0.2, 2), pick(0.0, -3, 3)
            if kind == "BEZIER":
                p.co = at
                p.handle_left, p.handle_right = [[a + r.uniform(-size, size) / 2 for a in at] for _ in range(2)]
                p.handle_left_type = r.choice(["FREE", "AUTO", "VECTOR", "ALIGNED"])
                p.handle_right_type = p.handle_left_type if r.random() < 0.7 else r.choice(["FREE", "AUTO", "VECTOR", "ALIGNED"])
            else:
                p.co = [*at, pick(1.0, 0.3, 3) if kind == "NURBS" else 1.0]
        if kind == "NURBS":
            sp.order_u = r.randint(2, 6)
            sp.use_endpoint_u, sp.use_bezier_u = r.random() < 0.5, r.random() < 0.3
        sp.tilt_interpolation, sp.radius_interpolation = [r.choice(["LINEAR", "CARDINAL", "BSPLINE", "EASE"]) for _ in range(2)]
        sp.use_cyclic_u = round_about or r.random() < 0.4
        sp.resolution_u, sp.use_smooth = r.choice([1, 2, 3, 5, 12]), r.random() < 0.6
        return sp

    for name, kinds in [("bevel round", ["BEZIER"]), ("bevel open", ["POLY"]), ("bevel both", ["NURBS", "POLY"]),
                        ("taper poly", ["POLY"]), ("taper bezier", ["BEZIER"])]:
        cu = bpy.data.curves.new(name, "CURVE")
        cu.dimensions = "3D" if name == "bevel both" else "2D"
        for kind in kinds:
            sp = spline(cu, kind, 4, 0.3, (0.1, 0, 0), name == "bevel round")
            sp.use_cyclic_u = name == "bevel round" or kind == "NURBS"
            if "taper" in name:
                points = sp.bezier_points if kind == "BEZIER" else sp.points
                for i, p in enumerate(points):
                    p.co = [i * 0.7 + 0.1, r.uniform(0.2, 1.5), 0, 1][:len(p.co)]
        linked(name, cu).scale = (0.7, 1.3, 1.0)

    for case in range(160):
        name = f"case {case}"
        cu = bpy.data.curves.new(name, "CURVE")
        for _ in range(3):
            cu.materials.append(None)
        is_flat = r.random() < 0.55
        for _ in range(r.choice([1, 1, 2, 3, 5])):
            # Flat ones mostly around one another, and apart.
            around = is_flat and r.random() < 0.7
            kind = r.choice(["POLY", "BEZIER", "BEZIER", "NURBS"])
            count = r.randint(3, 9) if around else r.choice([1, 2, 2, 3, 4, 5, 7])
            middle = [r.choice([0, 0, 0.2, 2.5]), r.choice([0, 0, 0.1]), 0]
            sp = spline(cu, kind, count, r.uniform(0.3, 1.5), middle, around)
            sp.material_index = r.choice([0, 0, 0, 1, 2])
        cu.dimensions = "2D" if is_flat else "3D"
        cu.fill_mode = r.choice(["NONE", "FRONT", "BACK", "BOTH", "BOTH", "BOTH"] if is_flat else ["FULL", "FULL", "HALF", "FRONT", "BACK"])
        cu.fill_solver, cu.fill_rule = r.choice(["SWEEP_LINE", "CDT"]), r.choice(["EVEN_ODD", "NONZERO"])
        cu.extrude, cu.bevel_depth, cu.offset = pick(0.0, 0.05, 0.5), pick(0.0, 0.02, 0.4), 0.0 if r.random() < 0.7 else r.uniform(-0.2, 0.2)
        cu.bevel_resolution = r.choice([0, 0, 1, 2, 4])
        if r.random() < 0.25:
            cu.bevel_mode = "OBJECT"
            cu.bevel_object = bpy.data.objects[r.choice(["bevel round", "bevel open", "bevel both"])]
        if r.random() < 0.25:
            cu.taper_object = bpy.data.objects[r.choice(["taper poly", "taper bezier"])]
            cu.taper_radius_mode, cu.use_map_taper = r.choice(["OVERRIDE", "MULTIPLY", "ADD"]), r.random() < 0.5
        if r.random() < 0.35:
            cu.bevel_factor_start, cu.bevel_factor_end = pick(0.0, 0, 1), pick(1.0, 0, 1)
            cu.bevel_factor_mapping_start, cu.bevel_factor_mapping_end = [r.choice(["RESOLUTION", "SEGMENTS", "SPLINE"]) for _ in range(2)]
        cu.use_fill_caps = r.random() < 0.4
        cu.twist_mode, cu.twist_smooth = r.choice(["Z_UP", "MINIMUM", "MINIMUM", "TANGENT"]), 0.0 if r.random() < 0.7 else r.uniform(0.1, 3)
        cu.use_radius = r.random() < 0.8
        linked(name, cu)

    adds = [bpy.ops.surface.primitive_nurbs_surface_surface_add, bpy.ops.surface.primitive_nurbs_surface_torus_add,
            bpy.ops.surface.primitive_nurbs_surface_sphere_add, bpy.ops.surface.primitive_nurbs_surface_cylinder_add,
            bpy.ops.surface.primitive_nurbs_surface_circle_add, bpy.ops.surface.primitive_nurbs_surface_curve_add]
    for case in range(36):
        adds[case % 6]()
        ob = bpy.context.object
        ob.name = ob.data.name = f"surface {case}"
        for sp in ob.data.splines:
            for p in sp.points:
                p.co = [*[x + r.uniform(-0.2, 0.2) for x in p.co[:3]], p.co[3] if case < 12 else pick(1.0, 0.3, 3)]
            sp.resolution_u, sp.resolution_v = r.randint(1, 6), r.randint(1, 6)
            sp.order_u, sp.order_v = r.randint(2, 5), r.randint(2, 5)
            sp.use_cyclic_u, sp.use_cyclic_v = r.random() < 0.4, r.random() < 0.4
            sp.use_endpoint_u, sp.use_endpoint_v = r.random() < 0.5, r.random() < 0.5
            sp.use_smooth = r.random() < 0.6
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)


def legacy_checks(path):
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    out = {}
    for ob in bpy.data.objects:
        cu = ob.data
        evaluated = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
        me = evaluated.to_mesh()
        out[ob.name] = {"objects": [o.name if o else None for o in (cu.bevel_object, cu.taper_object)],
                        "scale": [num(x) for x in ob.scale], "size": [len(me.vertices), len(me.polygons)], **mesh_digest(me)}
        evaluated.to_mesh_clear()
    return {"meshes": out}


def topology_checks(paths):
    import array as arrays

    def ask(me, domain, node, output, sort=0):
        """One answer of a topology node for each element."""
        tree = bpy.data.node_groups.new("t", "GeometryNodeTree")
        for way in ("INPUT", "OUTPUT"):
            tree.interface.new_socket("Geometry", in_out=way, socket_type="NodeSocketGeometry")
        nodes, links = tree.nodes, tree.links
        store = nodes.new("GeometryNodeStoreNamedAttribute")
        store.data_type, store.domain = "INT", domain
        store.inputs["Name"].default_value = "answer"
        topology = nodes.new(node)
        if "Sort Index" in topology.inputs:
            topology.inputs["Sort Index"].default_value = sort
        links.new(nodes.new("NodeGroupInput").outputs[0], store.inputs["Geometry"])
        links.new(topology.outputs[output], next(i for i in store.inputs if i.enabled and i.name == "Value"))
        links.new(store.outputs[0], nodes.new("NodeGroupOutput").inputs[0])
        ob = bpy.data.objects.new("asked", me)
        bpy.context.scene.collection.objects.link(ob)
        ob.modifiers.new("n", "NODES").node_group = tree
        data = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.attributes["answer"].data
        values = arrays.array("i", [0]) * len(data)
        data.foreach_get("value", values)
        bpy.data.objects.remove(ob)
        bpy.data.node_groups.remove(tree)
        return values

    def users(me, domain, node, output):
        """The users of each element, one after another as the map has them."""
        counts = ask(me, domain, node, "Total")
        rounds = [ask(me, domain, node, output, k) for k in range(max(counts, default=0))]
        return [rounds[k][i] for i, n in enumerate(counts) for k in range(n)], counts

    out = {"meshes": {}, "hiding": []}
    for path in paths:
        bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
        name = path.replace("\\", "/").rsplit("/", 1)[-1].rsplit(".", 1)[0]
        for me in list(bpy.data.meshes):
            copy = me.copy()
            got = {}
            for key, domain, node, output in [
                    ("vert_to_corner", "POINT", "GeometryNodeCornersOfVertex", "Corner Index"),
                    ("vert_to_edge", "POINT", "GeometryNodeEdgesOfVertex", "Edge Index"),
                    ("edge_to_corner", "EDGE", "GeometryNodeCornersOfEdge", "Corner Index"),
            ]:
                indices, counts = users(copy, domain, node, output)
                got[key] = [len(indices), fnv(indices), fnv(counts)]
            faces = ask(copy, "CORNER", "GeometryNodeFaceOfCorner", "Face Index")
            got["corner_to_face"] = [len(faces), fnv(faces)]
            out["meshes"][f"{name}/{me.name}"] = got
            bpy.data.meshes.remove(copy)

    r = random.Random(537)
    bpy.ops.wm.read_factory_settings(use_empty=True)

    def layers(me):
        return {name: "".join("01"[v.value] for v in me.attributes[name].data) if name in me.attributes else None
                for name in (".hide_vert", ".hide_edge", ".hide_poly", ".select_vert", ".select_edge", ".select_poly")}

    for case in range(48):
        w, h = r.randint(1, 6), r.randint(1, 5)
        faces = [[y * (w + 1) + x, y * (w + 1) + x + 1, y * (w + 1) + x + w + 2, y * (w + 1) + x + w + 1]
                 for y in range(h) for x in range(w) if r.random() < 0.8] or [[0, 1, w + 2, w + 1]]
        count = (w + 1) * (h + 1)
        me = bpy.data.meshes.new("hidden")
        # With loose edges, and loose vertices where faces are missing.
        me.from_pydata([(i % (w + 1), i // (w + 1), 0) for i in range(count + 3)], [(count, count + 1), (0, count)], faces)
        ob = bpy.data.objects.new("hidden", me)
        bpy.context.scene.collection.objects.link(ob)
        bpy.context.view_layer.objects.active = ob
        bpy.ops.object.mode_set(mode="WEIGHT_PAINT")
        by_vertex = bool(case % 2)
        me.use_paint_mask, me.use_paint_mask_vertex = not by_vertex, by_vertex
        items = me.vertices if by_vertex else me.polygons
        steps = []
        for step in range(3):
            chance = r.choice([0.0, 0.2, 0.5, 1.0])
            items.foreach_set("select", [r.random() < chance for _ in items])
            before = layers(me)
            unselected = r.random() < 0.3
            (bpy.ops.paint.vert_select_hide if by_vertex else bpy.ops.paint.face_select_hide)(unselected=unselected)
            steps.append({"before": before, "unselected": unselected, "after": layers(me)})
        corners = [0] * len(me.loops)
        me.loops.foreach_get("edge_index", corners)
        out["hiding"].append({"verts": count + 3, "edges": [list(e.vertices) for e in me.edges], "faces": faces,
                              "corner_edges": corners, "by_vertex": by_vertex, "steps": steps})
        bpy.ops.object.mode_set(mode="OBJECT")
        bpy.data.objects.remove(ob)
        bpy.data.meshes.remove(me)
    return out


def text_checks(font_path):
    r, shapes = random.Random(541), random.Random(542)
    font = bpy.data.fonts.load(font_path)
    words = ["Text", "a-b", "Wide", "e\u0301te\u0301", "\u00e9", "x", "lines", "of", "many", "different", "lengths", "go", "here-and-there",
             "q\u0316", "0123", "\u00df\u03b1"]
    cases = []
    for case in range(120):
        cu = bpy.data.curves.new("t", "FONT")
        cu.font = font
        cu.font_bold, cu.font_italic, cu.font_bold_italic = [font if r.random() < 0.8 else cu.font] * 3
        body = ""
        for _ in range(r.randint(0, 14)):
            body += r.choice(words) + r.choice([" ", " ", " ", "\n", "  ", "\t", "-"])
        cu.body = body
        pick = lambda usual, low, high: usual if r.random() < 0.4 else single(r.uniform(low, high))
        cu.size = pick(1.0, 0.3, 3)
        cu.shear = pick(0.0, -1, 1)
        cu.offset_x, cu.offset_y = pick(0.0, -2, 2), pick(0.0, -2, 2)
        cu.space_character, cu.space_word, cu.space_line = pick(1.0, 0.3, 2.5), pick(1.0, 0.3, 2.5), pick(1.0, 0.5, 2)
        cu.small_caps_scale = pick(0.75, 0.3, 1)
        cu.underline_position, cu.underline_height = pick(0.0, -0.2, 0.8), pick(0.05, 0.01, 0.4)
        cu.align_x = r.choice(["LEFT", "CENTER", "RIGHT", "JUSTIFY", "FLUSH"])
        cu.align_y = r.choice(["TOP_BASELINE", "TOP", "CENTER", "BOTTOM", "BOTTOM_BASELINE"])
        cu.overflow = r.choice(["NONE", "SCALE", "TRUNCATE"])
        for i in range(r.choice([1, 1, 1, 2, 3])):
            if i:
                bpy.context.scene.collection.objects.link(ob := bpy.data.objects.new("adds a box", cu))
                with bpy.context.temp_override(object=ob, active_object=ob):
                    bpy.context.view_layer.objects.active = ob
                    bpy.ops.font.textbox_add()
                bpy.data.objects.remove(ob)
        for box in cu.text_boxes:
            kind = r.random()
            box.x, box.y = pick(0.0, -1, 1), pick(0.0, -1, 1)
            box.width = 0.0 if kind < 0.25 else single(r.uniform(0.3, 9))
            box.height = 0.0 if kind > 0.75 or kind < 0.1 else single(r.uniform(0.5, 9))
        if len(cu.materials) == 0:
            for _ in range(3):
                cu.materials.append(None)
        for f in cu.body_format:
            f.use_bold, f.use_italic = r.random() < 0.1, r.random() < 0.1
            f.use_underline, f.use_small_caps = r.random() < 0.3, r.random() < 0.2
            f.kerning, f.material_index = (single(r.uniform(-10, 10)) if r.random() < 0.2 else 0.0), r.randrange(3)
        ob = bpy.data.objects.new("text", cu)
        bpy.context.scene.collection.objects.link(ob)
        bpy.context.view_layer.update()
        made = ob.to_curve(bpy.context.evaluated_depsgraph_get())
        splines = []
        for s in made.splines:
            points = s.bezier_points if s.type == "BEZIER" else s.points
            kinds = {"FREE": 0, "AUTO": 1, "VECTOR": 2, "ALIGNED": 3}
            is_letter = s.type == "BEZIER"
            parts = [("handle_left", 3), ("co", 3), ("handle_right", 3)] if is_letter else [("co", 4)]
            places = bytes.fromhex("".join(hexed(points, name, width) for name, width in parts))
            places = [int.from_bytes(places[i:i + 4], "little") for i in range(0, len(places), 4)]
            types = [kinds[k] for p in points for k in (p.handle_left_type, p.handle_right_type)] if is_letter else []
            splines.append([s.type, s.character_index, s.material_index, int(s.use_cyclic_u), int(s.use_smooth), len(points),
                            fnv(places), fnv(types)])
        ob.to_curve_clear()
        # The same text as a mesh.
        shape = lambda usual, low, high: usual if shapes.random() < 0.5 else single(shapes.uniform(low, high))
        cu.extrude, cu.bevel_depth, cu.offset = shape(0.0, 0.01, 0.3), shape(0.0, 0.01, 0.1), shape(0.0, -0.02, 0.02)
        cu.bevel_resolution, cu.resolution_u = shapes.choice([0, 1, 3]), shapes.choice([1, 2, 4])
        cu.fill_mode = shapes.choice(["NONE", "FRONT", "BACK", "BOTH", "BOTH"])
        cu.fill_solver, cu.fill_rule = shapes.choice(["SWEEP_LINE", "CDT"]), shapes.choice(["EVEN_ODD", "NONZERO"])
        bpy.context.view_layer.update()
        evaluated = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh = mesh_digest(evaluated.to_mesh())
        evaluated.to_mesh_clear()
        cases.append({
            "mesh": mesh,
            "shape": [num(cu.extrude), num(cu.bevel_depth), num(cu.offset)],
            "counts": [cu.bevel_resolution, cu.resolution_u, {"NONE": 0, "FRONT": 2, "BACK": 4, "BOTH": 6}[cu.fill_mode],
                       ["SWEEP_LINE", "CDT"].index(cu.fill_solver), ["EVEN_ODD", "NONZERO"].index(cu.fill_rule)],
            "body": [ord(c) for c in cu.body],
            "format": [[f.use_bold | f.use_italic << 1 | f.use_underline << 2 | f.use_small_caps << 4, num(f.kerning), f.material_index]
                       for f in cu.body_format],
            "boxes": [[num(b.x), num(b.y), num(b.width), num(b.height)] for b in cu.text_boxes],
            "settings": {k: num(getattr(cu, k)) for k in ("size", "shear", "offset_x", "offset_y", "space_character", "space_word",
                                                           "space_line", "small_caps_scale", "underline_position", "underline_height")},
            "align_x": ["LEFT", "CENTER", "RIGHT", "JUSTIFY", "FLUSH"].index(cu.align_x),
            "align_y": ["TOP_BASELINE", "TOP", "CENTER", "BOTTOM_BASELINE", "BOTTOM"].index(cu.align_y),
            "overflow": ["NONE", "SCALE", "TRUNCATE"].index(cu.overflow),
            "splines": splines,
        })
        bpy.data.objects.remove(ob)
        bpy.data.curves.remove(cu)
    return {"cases": cases}


argv = sys.argv[sys.argv.index("--") + 1:]
if argv[0] in ("ngons", "curvefile", "legacyfile"):
    {"ngons": ngon_file, "curvefile": curve_file, "legacyfile": legacy_file}[argv[0]](argv[1])
else:
    result = {"math": math_checks, "trees": tree_checks, "mesh": lambda: mesh_checks(argv[1]),
              "measures": lambda: measure_checks(argv[1]), "validate": validate_checks,
              "blend": blend_checks, "timecodes": timecode_checks, "curves": lambda: curve_checks(argv[1]),
              "text": lambda: text_checks(argv[1]), "domains": lambda: every_type_checks(argv[1]),
              "legacy": lambda: legacy_checks(argv[1]), "neighbors": neighbor_checks, "topology": lambda: topology_checks(argv[2:]),
              "booleans": boolean_checks, "delaunay": delaunay_checks,
              "textures": texture_checks}[argv[0]]()
    result["blender_version"] = list(bpy.app.version)
    with open(argv[1] if argv[0] == "topology" else argv[-1], "w", encoding="utf-8", newline="\n") as f:
        json.dump(result, f, separators=(",", ":"), sort_keys=True)
        f.write("\n")
