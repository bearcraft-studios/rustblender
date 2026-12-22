# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Objects with modifiers as Blender's dependency graph evaluates them, for `crates/depsgraph/tests/geometry.rs`.

    blender -b --factory-startup --python-exit-code 1 --python depsgraph_geometry_reference.py -- OUT_FOLDER

Writes v503_geometry.blend and v503_geometry.json.gz: {"frames": [...], "objects": {name: [{"world": 16 numbers,
"mesh": mesh}, a frame each]}}, the meshes as in `bmesh_reference.py`. The file is read again before it is evaluated,
so that both sides start from the same bytes; the names of folders are blanked in it afterwards.
"""

import gzip
import json
import os
import sys

import bpy
import zstandard

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import bmesh_reference as ref  # noqa: E402

FRAMES = [1, 7, 20]


def blank(path):
    """Takes the names of the user's folders out of the file, as `updates_reference.py` does."""
    with open(path, "rb") as f:
        data = f.read()
    home = os.path.expanduser("~")
    for folder in (os.path.dirname(os.path.abspath(path)), home):
        for name in {folder, folder.replace("\\", "/")}:
            data = data.replace(name.encode(), b"x" * len(name.encode()))
    if os.path.basename(home).lower().encode() in data.lower():
        raise SystemExit("the user's folder is still named in the file")
    with open(path, "wb") as f:
        f.write(zstandard.ZstdCompressor(level=19).compress(data))


def mesh_object(name, kind, **args):
    getattr(bpy.ops.mesh, f"primitive_{kind}_add")(**args)
    ob = bpy.context.object
    ob.name = ob.data.name = name
    group = ob.vertex_groups.new(name="Group")
    for v in ob.data.vertices:
        if v.index % 3 != 1:
            group.add([v.index], (v.index % 5) / 4, "REPLACE")
    for i in range(2):
        ob.data.materials.append(bpy.data.materials.new(f"{name}{i}"))
    for p in ob.data.polygons:
        p.material_index = p.index % 2
    return ob


def empty(name, location, rotation=(0, 0, 0), scale=(1, 1, 1)):
    ob = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(ob)
    ob.location, ob.rotation_euler, ob.scale = location, rotation, scale
    return ob


def add(ob, kind, **props):
    md = ob.modifiers.new(kind.title(), kind)
    for name, value in props.items():
        if isinstance(value, (tuple, list)):
            getattr(md, name)[:] = value
        else:
            setattr(md, name, value)
    return md


def keyed(owner, path, *values):
    for frame, value in zip((1, 20), values):
        setattr(owner, path, value)
        owner.keyframe_insert(path, frame=frame)


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.use_simplify = True
    scene.render.simplify_subdivision = 2
    target = empty("Target", (0.4, -0.3, 0.2), (0.3, 0.1, 0.5), (1.2, 0.9, 1.1))
    keyed(target, "location", (0.4, -0.3, 0.2), (1.1, 0.5, -0.4))

    mesh_object("Plain", "cube", location=(1, 2, 3))
    add(mesh_object("SubsurfSimplified", "cube"), "SUBSURF", levels=3)
    add(mesh_object("Subsurf", "torus", major_segments=8, minor_segments=6), "SUBSURF", levels=1)
    ob = mesh_object("WaveDisplace", "grid", x_subdivisions=12, y_subdivisions=9)
    add(ob, "DISPLACE", strength=0.3, vertex_group="Group")
    add(ob, "WAVE", height=0.4, width=0.8, speed=0.1)
    ob = mesh_object("MirrorBevel", "cube", location=(0.5, 0.2, 0), rotation=(0.2, 0.4, 0.1))
    add(ob, "MIRROR", mirror_object=target)
    add(ob, "BEVEL", width=0.1, segments=2)
    cap = mesh_object("Cap", "cube", size=0.5)
    add(cap, "SUBSURF", levels=1)
    ob = mesh_object("Array", "cube", size=1)
    add(ob, "ARRAY", count=4, use_object_offset=True, offset_object=target, start_cap=cap)
    ob = mesh_object("Twist", "cylinder", vertices=10, depth=3)
    md = add(ob, "SIMPLE_DEFORM", deform_method="TWIST", origin=target)
    keyed(md, "angle", 0.2, 2.1)
    ob = mesh_object("Hook", "grid", x_subdivisions=7, y_subdivisions=7)
    add(ob, "HOOK", object=target, vertex_group="Group", falloff_type="NONE")
    ob = mesh_object("CastSmooth", "cylinder", vertices=12)
    add(ob, "CAST", factor=0.6, object=target)
    add(ob, "SMOOTH", factor=0.4, iterations=3)
    ob = mesh_object("SolidWeld", "grid", x_subdivisions=5, y_subdivisions=4)
    add(ob, "SOLIDIFY", thickness=0.2)
    add(ob, "WELD", merge_threshold=0.001)
    add(ob, "TRIANGULATE")
    ob = mesh_object("ShapesSubsurf", "cube")
    ob.shape_key_add(name="Basis")
    shape = ob.shape_key_add(name="Wide")
    for i, p in enumerate(shape.data):
        p.co = (p.co.x * 1.5, p.co.y + 0.1 * i, p.co.z)
    shape.vertex_group = "Group"
    keyed(shape, "value", 0.1, 0.9)
    add(ob, "SUBSURF", levels=1)
    ob = mesh_object("Shapes", "cube")
    ob.shape_key_add(name="Basis")
    shape = ob.shape_key_add(name="Tall")
    for p in shape.data:
        p.co.z *= 2.5
    keyed(shape, "value", 0.0, 1.0)
    add(mesh_object("Hidden", "cube"), "SUBSURF", levels=2, show_viewport=False)
    ob = mesh_object("MaskWire", "grid", x_subdivisions=6, y_subdivisions=6)
    add(ob, "MASK", vertex_group="Group", threshold=0.2)
    add(ob, "WIREFRAME", thickness=0.05)
    ob = mesh_object("BuildSplit", "torus", major_segments=9, minor_segments=5)
    keyed(add(ob, "BUILD", frame_start=1, frame_duration=30), "frame_duration", 30, 25)
    add(ob, "EDGE_SPLIT", split_angle=0.5)
    ob = mesh_object("Decimate", "torus", major_segments=12, minor_segments=8)
    add(ob, "DECIMATE", decimate_type="DISSOLVE", angle_limit=0.6)
    ob = mesh_object("WarpUv", "grid", x_subdivisions=5, y_subdivisions=5)
    add(ob, "WARP", object_from=cap, object_to=target, falloff_radius=3)
    add(ob, "UV_WARP", object_from=cap, object_to=target, uv_layer=ob.data.uv_layers[0].name)
    ob = mesh_object("Rest", "cube")
    ob.add_rest_position_attribute = True
    add(ob, "DISPLACE", strength=0.5)
    # Bound in the file, to the points the first modifier makes at the first frame.
    for name, kind, operator, props in (
        ("BoundSmooth", "CORRECTIVE_SMOOTH", "correctivesmooth_bind", {"rest_source": "BIND", "iterations": 6}),
        ("BoundLaplacian", "LAPLACIANDEFORM", "laplaciandeform_bind", {"vertex_group": "Group", "iterations": 2}),
    ):
        ob = mesh_object(name, "cylinder", vertices=9, depth=3)
        keyed(add(ob, "SIMPLE_DEFORM", deform_method="TWIST"), "angle", 0.2, 1.4)
        md = add(ob, kind, **props)
        scene.frame_set(1)
        assert getattr(bpy.ops.object, operator)(modifier=md.name) == {"FINISHED"} and md.is_bind
    # And to the surface of a sphere that bends; only a part of its vertices.
    ball = mesh_object("SurfaceTarget", "uv_sphere", segments=12, ring_count=7, radius=2)
    ball.location = (0.3, -0.2, 0.1)
    keyed(add(ball, "SIMPLE_DEFORM", deform_method="BEND"), "angle", 0.1, 1.2)
    ob = mesh_object("BoundSurface", "cylinder", vertices=9, depth=3)
    keyed(add(ob, "SIMPLE_DEFORM", deform_method="TWIST"), "angle", 0.2, 1.4)
    md = add(ob, "SURFACE_DEFORM", target=ball, falloff=3.0, vertex_group="Group", use_sparse_bind=True, strength=0.8)
    scene.frame_set(1)
    assert bpy.ops.object.surfacedeform_bind(modifier=md.name) == {"FINISHED"} and md.is_bound
    # And to a cage that bends, both ways.
    cage = mesh_object("Cage", "ico_sphere", subdivisions=2, radius=2.6)
    cage.location = (0.1, 0.2, -0.1)
    keyed(add(cage, "SIMPLE_DEFORM", deform_method="BEND"), "angle", 0.1, 1.2)
    for name, dynamic in (("BoundCage", False), ("BoundCageGrid", True)):
        ob = mesh_object(name, "cylinder", vertices=9, depth=3)
        keyed(add(ob, "SIMPLE_DEFORM", deform_method="TWIST"), "angle", 0.2, 1.4)
        md = add(ob, "MESH_DEFORM", object=cage, precision=3, vertex_group="Group", use_dynamic_bind=dynamic)
        scene.frame_set(1)
        assert bpy.ops.object.meshdeform_bind(modifier=md.name) == {"FINISHED"} and md.is_bound
    child = empty("VertexChild", (0.1, 0.2, 0.3))
    child.parent, child.parent_type = bpy.data.objects["WaveDisplace"], "VERTEX"
    child.parent_vertices[0] = 17
    ob = mesh_object("Skinned", "cube")
    rig = bpy.data.objects.new("Rig", bpy.data.armatures.new("Rig"))
    scene.collection.objects.link(rig)
    add(ob, "ARMATURE", object=rig)


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    build()
    path = os.path.join(out, "v503_geometry.blend")
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=False)
    bpy.ops.wm.open_mainfile(filepath=path)
    # A last Subdivision Surface is left to the drawing code otherwise.
    bpy.context.preferences.system.use_gpu_subdivision = False
    scene = bpy.context.scene
    objects = {ob.name: [] for ob in scene.objects if ob.name != "Rig"}
    for frame in FRAMES:
        scene.frame_set(frame)
        graph = bpy.context.evaluated_depsgraph_get()
        for name, rows in objects.items():
            ob = bpy.data.objects[name].evaluated_get(graph)
            rows.append({
                "world": [x for col in ob.matrix_world.transposed() for x in col],
                "mesh": ref.dump(ob.data) if ob.type == "MESH" else None,
            })
    doc = {"blender": bpy.app.version_string, "frames": FRAMES, "objects": objects}
    with gzip.GzipFile(os.path.join(out, "v503_geometry.json.gz"), "wb", 9, mtime=0) as f:
        f.write(json.dumps(doc, separators=(",", ":")).encode())
    blank(path)
    print("GEOMETRY", len(objects), "objects", len(FRAMES), "frames")


main()
