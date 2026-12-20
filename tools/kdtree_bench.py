# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Blender's side of `kdtree_bench` (crates/blenlib/examples/kdtree_bench.rs).

    blender -b --factory-startup [-t 1] --python kdtree_bench.py -- [SIDE...]

Geometry nodes that build the newer kd-tree and ask it, on the same points. Prints the best of a few
runs in milliseconds, without what the same nodes take when they need no tree.
"""

import sys
import time

import bpy
import numpy as np


def evaluate(ob, name, value):
    """The best time of a few evaluations with one more node."""
    tree = bpy.data.node_groups.new("n", "GeometryNodeTree")
    for way in ("INPUT", "OUTPUT"):
        tree.interface.new_socket("Geometry", in_out=way, socket_type="NodeSocketGeometry")
    nodes, links = tree.nodes, tree.links
    to_points = nodes.new("GeometryNodeMeshToPoints")
    links.new(nodes.new("NodeGroupInput").outputs[0], to_points.inputs["Mesh"])
    last = to_points.outputs[0]
    if name == "merge":
        node = nodes.new("GeometryNodeMergeByDistance")
        links.new(last, node.inputs["Geometry"])
        next(s for s in node.inputs if s.name == "Distance").default_value = value
        last = node.outputs[0]
    elif name:
        node = nodes.new("GeometryNodeStoreNamedAttribute")
        node.data_type, node.inputs["Name"].default_value = "INT", "n"
        source = nodes.new("GeometryNodeIndexOfNearest" if name == "nearest" else "GeometryNodeInputIndex")
        links.new(last, node.inputs["Geometry"])
        links.new(source.outputs[0], next(s for s in node.inputs if s.enabled and s.name == "Value"))
        last = node.outputs[0]
    links.new(last, nodes.new("NodeGroupOutput").inputs[0])
    modifier = ob.modifiers.new("n", "NODES")
    modifier.node_group = tree
    bpy.context.view_layer.update()
    best = float("inf")
    for _ in range(5):
        ob.update_tag(refresh={"DATA"})
        start = time.perf_counter()
        bpy.context.view_layer.update()
        best = min(best, (time.perf_counter() - start) * 1e3)
    geometry = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).evaluated_geometry()
    left = len(geometry.pointcloud.points)
    ob.modifiers.remove(modifier)
    return best, left


for side in [int(x) for x in sys.argv[sys.argv.index("--") + 1:]] or (100, 1000, 2000):
    i = np.arange(side * side)
    x, y = (i % side).astype(np.float32), (i // side).astype(np.float32)
    co = np.stack([x, y, np.sin(x * 0.1) * np.cos(y * 0.13)], axis=1).astype(np.float32)
    me = bpy.data.meshes.new("points")
    me.vertices.add(len(co))
    me.vertices.foreach_set("co", co.ravel())
    ob = bpy.data.objects.new("points", me)
    bpy.context.scene.collection.objects.link(ob)
    print(len(co), "points")
    nothing, stored = evaluate(ob, None, 0)[0], evaluate(ob, "index", 0)[0]
    print(f"  (points alone {nothing:.1f} ms, with a number stored {stored:.1f} ms)")
    for what, distance in (("nothing to merge, near", 0.001), ("nothing to merge, wide", 0.99), ("merging", 1.5)):
        best, left = evaluate(ob, "merge", distance)
        print(f"  build and {what}: {best - nothing:.1f} ms, {left} left")
    print(f"  build and nearest other of each: {evaluate(ob, 'nearest', 0)[0] - stored:.1f} ms", flush=True)
    bpy.data.objects.remove(ob)
