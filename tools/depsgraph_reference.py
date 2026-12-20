# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""The dependency graph as Blender 5.3 builds and evaluates it, as the oracle for ours.

Run inside Blender, in the background, saving into a neutral folder (see make_test_blends.py):

    blender -b --factory-startup --python-exit-code 1 --python depsgraph_reference.py -- make OUT_DIR TAG
    blender -b FILE.blend --factory-startup --python-exit-code 1 --python depsgraph_reference.py -- \\
        dump OUT.json(.gz) [graph] [values] [render]
    blender -b --factory-startup --python-exit-code 1 --python depsgraph_reference.py -- graphs OUT_DIR FILES... or @LIST
    blender -b --factory-startup --python-exit-code 1 --python depsgraph_reference.py -- big OUT_DIR
    blender -b FILE.blend --factory-startup --python-exit-code 1 --python depsgraph_reference.py -- time

`make` writes OUT_DIR/TAG_depsgraph.blend (objects, parents of every kind, collections, instances, drivers,
keys, hidden things, two view layers, a background scene) and, with the scenes of
depsgraph_relations_scene.py, OUT_DIR/TAG_relations.blend (constraints, armatures, modifiers, physics, node
groups, the sequencer, cycles).

`dump` writes what Blender makes of a file:
- "graphs": for each view layer, and for rendering, every operation and relation of the graph by name, as
  `Depsgraph::describe` of ours writes them.
- "values": at each frame and after each edit, the world matrices and animated values of the evaluated objects
  (hexadecimal bytes of the floats), what `depsgraph.updates` says, and the instances to draw.

`graphs` only writes the first of these, for many files (local ones: their names are in what it writes).

`big` writes files for timings (not committed), `time` says how long Blender takes for them.
"""

import gzip
import json
import os
import re
import struct
import sys
import time

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

CODES = {
    "OBJECT": "OB", "MESH": "ME", "CURVE": "CU", "CURVES": "CV", "ARMATURE": "AR", "LATTICE": "LT", "LIGHT": "LA",
    "CAMERA": "CA", "MATERIAL": "MA", "TEXTURE": "TE", "WORLD": "WO", "NODETREE": "NT", "SCENE": "SC",
    "COLLECTION": "GR", "ACTION": "AC", "KEY": "KE", "IMAGE": "IM", "META": "MB", "FONT": "VF", "TEXT": "TX",
    "SOUND": "SO", "SPEAKER": "SK", "PARTICLE": "PA", "MASK": "MS", "MOVIECLIP": "MC", "LINESTYLE": "LS",
    "LIGHT_PROBE": "LP", "POINTCLOUD": "PT", "VOLUME": "VO", "GREASEPENCIL": "GP", "BRUSH": "BR", "PALETTE": "PL",
    "CACHEFILE": "CF", "SCREEN": "SR", "WINDOWMANAGER": "WM", "WORKSPACE": "WS", "LIBRARY": "LI",
    "PAINTCURVE": "PC", "GREASEPENCIL_V3": "GP",
}


def hexf(values):
    values = list(values)
    return struct.pack("<%df" % len(values), *values).hex()


def id_name(i):
    return CODES.get(i.id_type, i.id_type) + i.name


# ---------------------------------------------------------------------------------------------------------------
# The graph as text.

LABEL = re.compile(r'label="(.*?)", (?:style|shape)=')
NODE = re.compile(r'^"(\d+)" \[(.*)\]$')
EDGE = re.compile(r'^"(\d+)" -> "(\d+)" \[(.*)\]$')
PLACES = re.compile(r' \(orig: [^,]*, eval: [^,]*, is_visible_on_build (true|false)\)$')


def describe(depsgraph, path):
    """The operations and relations of a graph, by name."""
    depsgraph.debug_relations_graphviz(filepath=path)
    with open(path, encoding="utf-8", errors="surrogateescape") as f:
        text = f.read()
    os.remove(path)
    names, operations, relations = {}, [], []
    owner, component, visible = "", "", ""
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("graph [margin"):
            label = LABEL.search(line).group(1)
            if label.startswith("ID_REF : "):
                owner = PLACES.sub("", label[len("ID_REF : "):])
            else:
                kind, rest = label[1:].split("] ", 1)
                bone, _, flag = rest.rpartition(": (affects_visible_id: ")
                component = "%s|%s" % (kind, bone.strip().strip("'"))
                visible = " visible" if flag.startswith("true") else ""
            continue
        m = EDGE.match(line)
        if m:
            a, b, attributes = m.groups()
            name = re.search(r'id="(.*?)", (?:ltail|lhead|$)', attributes).group(1)
            kept = " cyclic" if 'color="red4"' in attributes else " kept" if 'color="blue4"' in attributes else ""
            flush = " no flush" if 'style="dashed"' in attributes else ""
            flush = " user only" if 'style="dotted"' in attributes else flush
            relations.append((a, b, "%s%s%s" % (name, kept, flush)))
            continue
        m = NODE.match(line)
        if m and "label=<<TABLE" not in line and 'shape="point"' not in line:
            label = LABEL.search(line).group(1).replace('\\"', '"')
            if label.startswith("TIMESOURCE"):
                names[m.group(1)] = "TIMESOURCE"
                continue
            if label.startswith("ID_REF"):
                continue
            name = "%s|%s|%s" % (owner, component, label)
            names[m.group(1)] = name
            kind = " noop" if '"#d9d9d9"' in line else " pinned" if '"#fccde5"' in line else ""
            operations.append(name + kind + visible)
    return {
        "operations": sorted(operations),
        "relations": sorted("%s -> %s: %s" % (names[a], names[b], r) for a, b, r in relations),
    }


class DumpEngine(bpy.types.RenderEngine):
    """Renders nothing: it is given the graph that renders are made from."""
    bl_idname = "DEPSGRAPH_DUMP"
    bl_label = "Depsgraph Dump"
    path = ""
    out = {}

    def render(self, depsgraph):
        DumpEngine.out["render " + depsgraph.view_layer.name] = describe(depsgraph, DumpEngine.path)


def graphs(tmp, with_render):
    out = {}
    window = bpy.context.window
    first = window.view_layer
    for layer in window.scene.view_layers:
        window.view_layer = layer
        out[layer.name] = describe(bpy.context.evaluated_depsgraph_get(), tmp)
    window.view_layer = first
    if with_render and window.scene.camera:
        bpy.utils.register_class(DumpEngine)
        DumpEngine.path, DumpEngine.out = tmp, {}
        scene = window.scene
        engine = scene.render.engine
        scene.render.engine = "DEPSGRAPH_DUMP"
        size, strips = scene.render.resolution_percentage, scene.render.use_sequencer
        scene.render.resolution_percentage, scene.render.use_sequencer = 1, False
        bpy.ops.render.render()
        scene.render.engine = engine
        scene.render.resolution_percentage, scene.render.use_sequencer = size, strips
        out.update(DumpEngine.out)
        bpy.utils.unregister_class(DumpEngine)
    return out


# ---------------------------------------------------------------------------------------------------------------
# Values.

def read_values(depsgraph):
    objects = {}
    for ob in depsgraph.ids:
        if ob.id_type != "OBJECT":
            continue
        objects[ob.name] = {
            "world": hexf(v for c in ob.matrix_world.transposed() for v in c),
            "loc": hexf(ob.location),
            "rot": hexf(ob.rotation_euler),
            "quat": hexf(ob.rotation_quaternion),
            "scale": hexf(ob.scale),
            "hide": [ob.hide_viewport, ob.hide_render],
            "custom": {k: float(v) for k, v in ob.items() if isinstance(v, (int, float))},
        }
    return objects


def read_originals(depsgraph):
    return {ob.name: hexf(list(ob.location) + list(ob.rotation_euler) + list(ob.scale))
            for ob in depsgraph.view_layer.objects}


def read_instances(depsgraph):
    out = []
    for i in depsgraph.object_instances:
        out.append([
            i.object.name, i.parent.name if i.is_instance else None,
            hexf(v for c in i.matrix_world.transposed() for v in c),
            i.random_id & 0xffffffff if i.is_instance else 0,
            list(i.persistent_id) if i.is_instance else [],
            hexf(list(i.orco) + list(i.uv)) if i.is_instance else "",
            i.show_self, i.show_particles,
        ])
    return out


def values():
    """What happens at each step: going to frames, then edits."""
    scene, layer = bpy.context.scene, bpy.context.view_layer
    seen = []

    def post(_scene, depsgraph):
        seen.append([[id_name(u.id), u.is_updated_transform, u.is_updated_geometry, u.is_updated_shading]
                     for u in depsgraph.updates])

    bpy.context.evaluated_depsgraph_get().update()
    bpy.app.handlers.depsgraph_update_post.append(post)
    bpy.app.handlers.frame_change_post.append(post)
    steps = []

    def step(what):
        depsgraph = bpy.context.evaluated_depsgraph_get()
        steps.append(dict(what, updates=seen[:], objects=read_values(depsgraph),
                          originals=read_originals(depsgraph), instances=read_instances(depsgraph)))
        del seen[:]

    layer.update()
    del seen[:]
    step({"do": "start"})
    for frame in (1, 5, 12.5, 30, 7):
        scene.frame_set(int(frame), subframe=frame % 1.0)
        step({"do": "frame", "frame": frame})

    # `ID.update_tag`: each kind of every object, and every other ID.
    for kind in ("OBJECT", "DATA", "TIME"):
        for ob in sorted(layer.objects, key=lambda o: o.name):
            ob.update_tag(refresh={kind})
            layer.update()
            steps.append({"do": "tag", "id": id_name(ob), "refresh": kind, "updates": seen[:]})
            del seen[:]
    for ids in (bpy.data.meshes, bpy.data.collections, bpy.data.actions, bpy.data.materials, bpy.data.lights,
                bpy.data.cameras, bpy.data.worlds, bpy.data.curves, bpy.data.lattices):
        for i in sorted(ids, key=lambda i: i.name):
            i.update_tag()
            layer.update()
            steps.append({"do": "tag", "id": id_name(i), "refresh": "", "updates": seen[:]})
            del seen[:]
    # Values set by hand.
    for n, ob in enumerate(sorted(layer.objects, key=lambda o: o.name)):
        if n % 5:
            continue
        ob.location = (n * 0.25, -1.5, 0.1 * n)
        layer.update()
        step({"do": "location", "id": id_name(ob), "value": hexf(ob.location)})
        ob.hide_viewport = not ob.hide_viewport
        layer.update()
        step({"do": "hide_viewport", "id": id_name(ob), "value": ob.hide_viewport})
    bpy.app.handlers.depsgraph_update_post.remove(post)
    bpy.app.handlers.frame_change_post.remove(post)
    return steps


def changes_only(steps):
    """Each step with the objects that are others than in the step before."""
    before = {"objects": {}, "originals": {}}
    for step in steps:
        for part, old in before.items():
            if part in step:
                now = step[part]
                step[part] = {k: v for k, v in now.items() if old.get(k) != v}
                step[part + "_gone"] = sorted(set(old) - set(now))
                before[part] = now
    old = None
    for step in steps:
        if "instances" in step:
            now = step["instances"]
            if now == old:
                del step["instances"]
            old = now
    return steps


def dump(out, parts, path=""):
    result = {"blender": bpy.app.version_string, "file": path}
    if not parts or "graph" in parts:
        result["graphs"] = graphs(out + ".dot", "render" in parts or not parts)
    if not parts or "values" in parts:
        result["values"] = changes_only(values())
    text = json.dumps(result, separators=(",", ":"), ensure_ascii=True) + "\n"
    with open(out, "wb") as f:
        f.write(gzip.compress(text.encode(), 9, mtime=0) if out.endswith(".gz") else text.encode())


# ---------------------------------------------------------------------------------------------------------------
# The test scene of plain objects.

def link(ob, *collections):
    for c in collections or (bpy.context.scene.collection,):
        c.objects.link(ob)
    return ob


def empty(name, *collections, loc=(0, 0, 0)):
    ob = link(bpy.data.objects.new(name, None), *collections)
    ob.location = loc
    return ob


def mesh_object(name, *collections, verts=None, faces=None, data=None):
    if data is None:
        data = bpy.data.meshes.new(name)
        verts = verts or [(x, y, 0.1 * x * y) for y in range(3) for x in range(3)]
        faces = faces or [(i, i + 1, i + 4, i + 3) for i in (0, 1, 3, 4)]
        data.from_pydata(verts, [], faces)
        uv = data.uv_layers.new(name="UVMap")
        for n, corner in enumerate(uv.data):
            corner.uv = (0.125 * n, 1.0 - 0.0625 * n)
    return link(bpy.data.objects.new(name, data), *collections)


def collection(name, parent=None):
    c = bpy.data.collections.new(name)
    (parent or bpy.context.scene.collection).children.link(c)
    return c


def driver(owner, path, index, expression, *variables):
    d = (owner.driver_add(path) if index is None else owner.driver_add(path, index)).driver
    d.type = "SCRIPTED"
    d.expression = expression
    for name, kind, *targets in variables:
        v = d.variables.new()
        v.name, v.type = name, kind
        for t, settings in zip(v.targets, targets):
            for key, value in settings.items():
                setattr(t, key, value)
    return d


def keys(ob, path, frames_values, index=-1):
    for frame, value in frames_values:
        setattr(ob, path, value)
        ob.keyframe_insert(path, index=index, frame=frame)


def make_plain():
    scene = bpy.context.scene
    root = empty("Root", loc=(1, 2, 3))
    keys(root, "location", [(1, (0, 0, 0)), (10, (1, 2, -1)), (30, (4, -2, 0.5))])
    keys(root, "rotation_euler", [(1, (0, 0, 0)), (30, (0.4, 1.1, -2.2))])
    # Every order of rotation, with deltas and parents.
    parent = root
    for i, mode in enumerate(("XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX", "QUATERNION", "AXIS_ANGLE")):
        ob = mesh_object("Rot." + mode)
        ob.parent = parent
        ob.rotation_mode = mode
        ob.location = (0.5, 0.1 * i, -0.2)
        ob.scale = (1.0 + 0.1 * i, 0.9, -1.1 if i == 3 else 1.05)
        ob.delta_location = (0.01, 0.02 * i, 0.03)
        ob.delta_scale = (1.1, 1.0, 0.95)
        if mode == "QUATERNION":
            ob.rotation_quaternion = (0.5, 0.1, -0.7, 0.3)
            ob.delta_rotation_quaternion = (0.9, 0.1, 0.2, 0.0)
        elif mode == "AXIS_ANGLE":
            ob.rotation_axis_angle = (0.8, 0.3, 0.4, 0.5)
        else:
            ob.rotation_euler = (0.3 * i, -0.7, 1.9)
            ob.delta_rotation_euler = (0.1, 0.05 * i, 0.2)
        parent = ob if i % 3 else root
    # Parents by vertices, control points and lattices.
    grid = mesh_object("Grid")
    grid.location = (2, 0, 1)
    grid.rotation_euler = (0.2, 0.4, 0.6)
    for name, kind, verts in (("Vert", "VERTEX", (4, 0, 0)), ("Vert3", "VERTEX_3", (0, 4, 8)),
                              ("VertOff", "VERTEX", (99, 0, 0))):
        ob = empty("By" + name, loc=(0.3, 0.2, 0.1))
        ob.parent = grid
        ob.parent_type = kind
        ob.parent_vertices = verts
        ob.matrix_parent_inverse = ((1, 0, 0, 0.5), (0, 1, 0, -0.5), (0, 0, 1, 0.25), (0, 0, 0, 1))
    lattice = link(bpy.data.objects.new("Lattice", bpy.data.lattices.new("Lattice")))
    lattice.location = (-1, 0, 2)
    by_lattice = mesh_object("ByLattice")
    by_lattice.parent, by_lattice.parent_type = lattice, "VERTEX"
    curve = bpy.data.curves.new("Curve", "CURVE")
    spline = curve.splines.new("BEZIER")
    spline.bezier_points.add(2)
    for i, p in enumerate(spline.bezier_points):
        p.co, p.handle_left, p.handle_right = (i, i * i, 0), (i - 0.3, i * i, 0.1), (i + 0.3, i * i, -0.1)
    curve_ob = link(bpy.data.objects.new("Curve", curve))
    by_curve = empty("ByCurveVert")
    by_curve.parent, by_curve.parent_type, by_curve.parent_vertices = curve_ob, "VERTEX", (1, 0, 0)
    # Axes to track with, and a mesh that two objects share.
    tracked = mesh_object("Tracked")
    tracked.parent = root
    tracked.track_axis, tracked.up_axis = "NEG_Y", "X"
    shared = mesh_object("Shared", data=grid.data)
    shared.parent = tracked
    # Collections: nested, hidden in each way, shown only as instances.
    a = collection("A")
    b = collection("B", a)
    c = collection("C", b)
    hidden = collection("Hidden")
    hidden.hide_viewport = True
    no_render = collection("NoRender", a)
    no_render.hide_render = True
    excluded = collection("Excluded")
    holdout = collection("Holdout")
    indirect = collection("Indirect")
    local = collection("Local")
    for coll, n in ((a, 2), (b, 2), (c, 1), (hidden, 2), (no_render, 1), (excluded, 2), (holdout, 1), (indirect, 1),
                    (local, 1)):
        for i in range(n):
            ob = mesh_object("In%s.%d" % (coll.name, i), coll)
            ob.location = (i, 0.5 * len(coll.name), 0.25 * n)
            ob.rotation_euler = (0.1 * i, 0.2, 0.3)
    mesh_object("InTwo", a, c)
    child = mesh_object("InC.child", c)
    child.parent = bpy.data.objects["InHidden.0"]
    hide_eye = mesh_object("HideEye")
    hide_view = mesh_object("HideViewport")
    hide_view.hide_viewport = True
    under_hidden = empty("UnderHidden", loc=(0, 0, 1))
    under_hidden.parent = hide_view
    hide_render = mesh_object("HideRender")
    hide_render.hide_render = True
    layer = bpy.context.view_layer
    layer.update()
    hide_eye.hide_set(True)
    children = layer.layer_collection.children
    children["Excluded"].exclude = True
    children["Holdout"].holdout = True
    children["Indirect"].indirect_only = True
    children["Local"].hide_viewport = True
    # Instances of collections, nested, with an offset, and hidden.
    a.instance_offset = (0.5, 0, -0.25)
    only = bpy.data.collections.new("OnlyInstanced")
    mesh_object("Only.0", only).rotation_euler = (0, 0, 1)
    inner = empty("Only.Inner", only, loc=(0, 2, 0))
    inner.instance_type, inner.instance_collection = "COLLECTION", c
    for i, coll in enumerate((a, only, hidden)):
        ob = empty("Instance." + coll.name, loc=(i, -3, 0))
        ob.scale = (1, 1 + 0.1 * i, -1 if i == 2 else 1)
        ob.instance_type, ob.instance_collection = "COLLECTION", coll
    inst_hidden = empty("Instance.Off", loc=(5, 5, 5))
    inst_hidden.instance_type, inst_hidden.instance_collection = "COLLECTION", only
    inst_hidden.hide_viewport = True
    # Instances on vertices and faces, with a child that makes some of its own.
    for kind, name in (("VERTS", "OnVerts"), ("FACES", "OnFaces")):
        on = mesh_object(name)
        on.location, on.rotation_euler = (0, 4, 1), (0.1, 0.2, 0.3)
        on.instance_type = kind
        on.use_instance_vertices_rotation = kind == "VERTS"
        on.use_instance_faces_scale, on.instance_faces_scale = True, 1.5
        on.show_instancer_for_render = kind == "FACES"
        on.show_instancer_for_viewport = kind == "VERTS"
        sub = mesh_object(name + ".child")
        sub.parent, sub.location, sub.scale = on, (0.1, 0, 0), (0.3, 0.3, 0.3)
        sub.track_axis, sub.up_axis = "POS_X", "Z"
        deep = empty(name + ".deep", loc=(0, 0.5, 0))
        deep.parent = on
        deep.instance_type, deep.instance_collection = "COLLECTION", c
        tri = mesh_object(name + ".tri", verts=[(0, 0, 0), (1, 0, 0), (0, 1, 0)], faces=[(0, 1, 2)])
        tri.parent, tri.instance_type = on, "FACES"
        mesh_object(name + ".tri.child").parent = tri
    # Drivers: of each kind of variable, of custom properties, hiding, and in a chain.
    root["factor"] = 0.5
    root["steps"] = 3
    root.keyframe_insert('["factor"]', frame=1)
    root["factor"] = 2.0
    root.keyframe_insert('["factor"]', frame=30)
    d0 = mesh_object("Driven.0")
    driver(d0, "location", 0, "v * 2", ("v", "SINGLE_PROP", {"id": root, "data_path": '["factor"]'}))
    driver(d0, "location", 2, "x + frame / 10", ("x", "TRANSFORMS", {"id": root, "transform_type": "LOC_X"}))
    d1 = mesh_object("Driven.1")
    driver(d1, "rotation_euler", 1, "d", ("d", "LOC_DIFF", {"id": d0}, {"id": root}))
    driver(d1, "rotation_euler", 2, "r", ("r", "ROTATION_DIFF", {"id": d0}, {"id": root}))
    driver(d1, "scale", 0, "1 + l", ("l", "SINGLE_PROP", {"id": d0, "data_path": "location[0]"}))
    d1["own"] = 1.0
    driver(d1, '["own"]', None, "frame")
    driver(d1, "location", 1, "o + steps", ("o", "SINGLE_PROP", {"id": d1, "data_path": '["own"]'}),
           ("steps", "SINGLE_PROP", {"id": root, "data_path": '["steps"]'}))
    d2 = mesh_object("Driven.2")
    driver(d2, "hide_viewport", None, "frame > 10")
    d2.parent = d1
    driver(d2, "location", 0, "e", ("e", "CONTEXT_PROP", {"context_property": "ACTIVE_SCENE", "data_path": "frame_end"}))
    mesh_object("Driven.3").parent = d2
    keys(hide_render, "hide_render", [(1, True), (12, False), (20, True)])
    # Materials, lights, cameras, the world, with nodes, keys and drivers.
    material = bpy.data.materials.new("Surface")
    grid.data.materials.append(material)
    value = material.node_tree.nodes.new("ShaderNodeValue")
    value.outputs[0].default_value = 0.5
    value.outputs[0].keyframe_insert("default_value", frame=1)
    group = bpy.data.node_groups.new("Group", "ShaderNodeTree")
    material.node_tree.nodes.new("ShaderNodeGroup").node_tree = group
    tex = material.node_tree.nodes.new("ShaderNodeTexCoord")
    tex.object = root
    light = bpy.data.lights.new("Lamp", "SPOT")
    light_ob = link(bpy.data.objects.new("Lamp", light))
    light_ob.parent = root
    driver(light, "energy", None, "x * 10", ("x", "SINGLE_PROP", {"id": root, "data_path": "location.x"}))
    camera = bpy.data.cameras.new("Camera")
    camera.dof.focus_object = root
    camera_ob = link(bpy.data.objects.new("Camera", camera))
    camera_ob.location, camera_ob.rotation_euler = (0, -8, 3), (1.2, 0, 0)
    scene.camera = camera_ob
    keys(camera, "lens", [(1, 30.0), (30, 60.0)])
    # Shape keys, with keys and a driver.
    shaped = mesh_object("Shaped")
    shaped.shape_key_add(name="Basis")
    up = shaped.shape_key_add(name="Up", from_mix=False)
    for p in up.data:
        p.co.z += 1.0
    keys(up, "value", [(1, 0.0), (30, 1.0)])
    side = shaped.shape_key_add(name="Side", from_mix=False)
    driver(side, "value", None, "v", ("v", "SINGLE_PROP", {"id": root, "data_path": '["factor"]'}))
    # A scene behind this one, and a second view layer.
    back = bpy.data.scenes.new("Behind")
    behind = bpy.data.objects.new("SetRoot", None)
    back.collection.objects.link(behind)
    behind_child = bpy.data.objects.new("SetMesh", grid.data)
    behind_child.parent = behind
    back.collection.objects.link(behind_child)
    scene.background_set = back
    second = scene.view_layers.new("Second")
    second.layer_collection.children["A"].exclude = True
    second.layer_collection.children["Hidden"].hide_viewport = True
    scene.frame_set(1)


def make(out_dir, tag):
    from depsgraph_relations_scene import make_relations
    for name, build in (("depsgraph", make_plain), ("relations", make_relations)):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        build()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out_dir, "%s_%s.blend" % (tag, name)), compress=True)


# ---------------------------------------------------------------------------------------------------------------
# Timings.

def make_big(out_dir):
    # Ten thousand objects in families of ten, whose first has keys.
    bpy.ops.wm.read_factory_settings(use_empty=True)
    cube = mesh_object("Cube").data
    parent = None
    for i in range(10000):
        ob = mesh_object("Object.%05d" % i, data=cube)
        ob.location = (i % 100, i // 100, 0)
        if i % 10 == 0:
            parent = ob
            keys(ob, "location", [(1, (i % 100, i // 100, 0)), (30, (i % 100, i // 100, 5))])
        else:
            ob.parent = parent
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out_dir, "big_objects.blend"), compress=True)
    # A rig of a thousand objects: chains of ten, each link with keys or driven by the one before.
    bpy.ops.wm.read_factory_settings(use_empty=True)
    cube = mesh_object("Cube").data
    previous = None
    for i in range(1000):
        ob = mesh_object("Link.%04d" % i, data=cube)
        ob.location = (0.5, 0, i % 10)
        if i % 10:
            ob.parent = previous
        if i % 3 == 0 or not i % 10:
            keys(ob, "rotation_euler", [(1, (0, 0, 0)), (15, (0.5, 0.1, -0.5)), (30, (0, 1, 0))])
        elif i % 3 == 1:
            driver(ob, "rotation_euler", 0, "v", ("v", "TRANSFORMS", {"id": previous, "transform_type": "ROT_Y"}))
        previous = ob
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out_dir, "big_rig.blend"), compress=True)


def timings():
    scene, layer = bpy.context.scene, bpy.context.view_layer
    out = {}

    def best(name, prepare, f, n=25):
        times = []
        for i in range(n):
            prepare(i)
            t = time.perf_counter()
            f(i)
            times.append((time.perf_counter() - t) * 1000.0)
        times.sort()
        out[name] = [round(times[0], 4), round(times[n // 2], 4)]

    def nothing(_):
        pass

    layer.update()
    ob = sorted(bpy.data.objects, key=lambda o: o.name)[1]
    roots = [o for o in layer.objects if o.parent is None]

    def move(i):
        ob.location.x = 0.1 * i

    def tag_roots(_):
        for o in roots:
            o.update_tag(refresh={"OBJECT"})

    def hide(_):
        ob.hide_viewport = not ob.hide_viewport

    def update(_):
        layer.update()

    best("frame", nothing, lambda i: scene.frame_set(2 + i % 28))
    best("move one object", move, update)
    best("move all", tag_roots, update)
    best("build and evaluate again", hide, update, 10)
    best("draw list", nothing, lambda _: sum(1 for _ in bpy.context.evaluated_depsgraph_get().object_instances), 10)
    print("TIMES", json.dumps(out))


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    if args[0] == "make":
        make(args[1], args[2])
    elif args[0] == "dump":
        dump(os.path.abspath(args[1]), args[2:])
    elif args[0] == "graphs":
        paths = args[2:]
        if paths[0].startswith("@"):
            with open(paths[0][1:], encoding="utf-8") as f:
                paths = f.read().split("\n")
        for path in filter(None, paths):
            out = os.path.join(args[1], "_".join(path.replace("\\", "/")[:-len(".blend")].split("/")[-3:]) + ".json.gz")
            # What ends Blender isn't tried again.
            if os.path.exists(out) or os.path.exists(out + ".began"):
                continue
            open(out + ".began", "w").close()
            try:
                # Saved by this version, so that what it makes of older files has no part in it.
                new = out[:-len(".json.gz")] + ".blend"
                bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
                bpy.ops.wm.save_as_mainfile(filepath=new, relative_remap=False, compress=True)
                bpy.ops.wm.open_mainfile(filepath=new, load_ui=False)
                dump(out, ["graph"], new)
                os.remove(out + ".began")
            except Exception as e:
                print("SKIPPED", path, e)
    elif args[0] == "big":
        make_big(args[1])
    elif args[0] == "time":
        timings()


if __name__ == "__main__":
    main()
