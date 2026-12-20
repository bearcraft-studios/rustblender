# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Make crates/blenloader/src/versioning/nodes.blend: the nodes versioning steps add to old files.

Some steps replace what an option did by new nodes. The original makes them with
`bke::node_add_node`, which fills them from the node's type and declaration (sockets, their
defaults, the storage). Those declarations are ported with the nodes themselves, later; until then
the steps copy nodes the original made, from this file: one group per kind of tree, holding each
node as just created, and whole groups a step adds. Run inside Blender 5.3.1 (the reference), from neutral folders (see
make_version_files.py):

    blender -b --factory-startup --python-exit-code 1 --python make_node_templates.py -- OUT.blend

The file holds only node groups (no screens, no scene).
"""

import sys

import bpy

FLT_MAX = 3.4028234663852886e38

TREES = {
    "Shader": ("ShaderNodeTree", [
        "NodeFrame", "NodeGroupInput", "NodeGroupOutput", "ShaderNodeAddShader", "ShaderNodeBackground",
        "ShaderNodeBsdfDiffuse", "ShaderNodeBsdfPrincipled", "ShaderNodeBsdfTransparent", "ShaderNodeBump",
        "ShaderNodeClamp",
        "ShaderNodeCombineXYZ", "ShaderNodeDisplacement", "ShaderNodeEmission", "ShaderNodeGamma",
        "ShaderNodeLightPath", "ShaderNodeMapping", "ShaderNodeMath", "ShaderNodeMix", "ShaderNodeMixShader", "ShaderNodeNewGeometry",
        "ShaderNodeOutputLight", "ShaderNodeOutputMaterial", "ShaderNodeOutputWorld", "ShaderNodeSeparateXYZ",
        "ShaderNodeShaderToRGB", "ShaderNodeTexNoise",
        "ShaderNodeTexVoronoi", "ShaderNodeTexWave", "ShaderNodeValue", "ShaderNodeVectorMath",
        "ShaderNodeVectorTransform",
    ]),
    "Geometry": ("GeometryNodeTree", [
        "FunctionNodeBooleanMath", "FunctionNodeCombineColor", "FunctionNodeCompare", "FunctionNodeEulerToRotation",
        "FunctionNodeInputBool", "FunctionNodeRotationToEuler", "FunctionNodeSeparateColor",
        "GeometryNodeCaptureAttribute", "GeometryNodeCornersOfFace", "GeometryNodeInputIndex",
        "GeometryNodeInputNamedAttribute", "GeometryNodeInputPosition", "GeometryNodeInputShadeSmooth",
        "GeometryNodeJoinGeometry", "GeometryNodePointsToVertices", "GeometryNodeRealizeInstances",
        "GeometryNodeSampleIndex", "GeometryNodeSampleNearest", "GeometryNodeSampleNearestSurface",
        "GeometryNodeSeparateComponents", "GeometryNodeSetShadeSmooth", "GeometryNodeStoreNamedAttribute",
        "GeometryNodeSwitch",
    ]),
    "Compositor": ("CompositorNodeTree", [
        "CompositorNodeGlare", "CompositorNodeImageCoordinates", "CompositorNodePremulKey",
        "CompositorNodeRelativeToPixel", "CompositorNodeSeparateColor", "CompositorNodeSetAlpha",
        "CompositorNodeTranslate", "CompositorNodeViewer",
    ]),
}


def auto_smooth():
    """The group that smooths by angle, as `add_auto_smooth_node_tree` makes it
    (source/blender/blenkernel/intern/mesh_legacy_convert.cc, v5.3.1): the same nodes and links in
    the same order, which is how the original knows it again."""
    tree = bpy.data.node_groups.new("Auto Smooth", "GeometryNodeTree")
    tree.is_modifier = True
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    tree.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    angle = tree.interface.new_socket("Angle", in_out="INPUT", socket_type="NodeSocketFloat")
    angle.subtype = "ANGLE"
    angle.min_value, angle.max_value = 0.0, 3.14159265358979

    def add(idname, x, y, **settings):
        node = tree.nodes.new(idname)
        node.location = (x, y)
        for name, value in settings.items():
            setattr(node, name, value)
        node.select = False
        return node

    output = add("NodeGroupOutput", 480, -100)
    input_angle = add("NodeGroupInput", -420, -300)
    input_mesh = add("NodeGroupInput", -60, -100)
    for node, used in ((input_angle, "Socket_2"), (input_mesh, "Socket_1")):
        for s in node.outputs:
            s.hide = s.identifier != used
    smooth_edge = add("GeometryNodeSetShadeSmooth", 120, -100, domain="EDGE")
    smooth_face = add("GeometryNodeSetShadeSmooth", 300, -100, domain="FACE")
    edge_angle = add("GeometryNodeInputMeshEdgeAngle", -420, -220)
    edge_smooth = add("GeometryNodeInputEdgeSmooth", -60, -160)
    face_smooth = add("GeometryNodeInputShadeSmooth", -240, -340)
    both = add("FunctionNodeBooleanMath", -60, -220, operation="AND")
    compare = add("FunctionNodeCompare", -240, -180, operation="LESS_EQUAL")

    def socket(sockets, identifier):
        return next(s for s in sockets if s.identifier == identifier)

    for source, out, target, into in (
        (edge_angle, "Unsigned Angle", compare, "A"),
        (smooth_face, "Geometry", output, "Socket_0"),
        (input_angle, "Socket_2", compare, "B"),
        (compare, "Result", both, "Boolean"),
        (face_smooth, "Smooth", both, "Boolean_001"),
        (input_mesh, "Socket_1", smooth_edge, "Geometry"),
        (edge_smooth, "Smooth", smooth_edge, "Selection"),
        (smooth_edge, "Geometry", smooth_face, "Geometry"),
        (both, "Boolean", smooth_edge, "Shade Smooth"),
    ):
        tree.links.new(socket(source.outputs, out), socket(target.inputs, into), handle_dynamic_sockets=False)
    return tree


def realize_instances():
    """`add_realize_node_tree` (source/blender/blenloader/intern/versioning_300.cc, v5.3.1)."""
    tree = bpy.data.node_groups.new("Realize Instances 2.93 Legacy", "GeometryNodeTree")
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    tree.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")

    def add(idname, x, y):
        node = tree.nodes.new(idname)
        node.location = (x, y)
        node.select = False
        return node

    source = add("NodeGroupInput", -400, 0)
    output = add("NodeGroupOutput", 500, 0)
    output.is_active_output = True
    join = add("GeometryNodeJoinGeometry", 325, 0)
    points = add("GeometryNodePointsToVertices", 150, -70)
    separate = add("GeometryNodeSeparateComponents", -25, 50)
    realize = add("GeometryNodeRealizeInstances", -225, 0)
    for a, k, b in (
        (source, 0, realize), (realize, 0, separate), (points, 0, join), (separate, 3, join),
        (separate, 1, points), (separate, 2, join), (separate, 0, join), (join, 0, output),
    ):
        tree.links.new(a.outputs[k], b.inputs[0], handle_dynamic_sockets=False)
    return tree


def offset_radius():
    """`offset_radius_node_tree_add` (source/blender/blenkernel/intern/grease_pencil_convert_legacy.cc, v5.3.1)."""
    tree = bpy.data.node_groups.new("Offset Radius GPv3 Conversion", "GeometryNodeTree")
    tree.is_modifier = True
    tree.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    offset = tree.interface.new_socket("Offset", in_out="INPUT", socket_type="NodeSocketFloat")
    offset.subtype = "DISTANCE"
    offset.min_value, offset.max_value = -FLT_MAX, FLT_MAX
    tree.interface.new_socket("Layer", in_out="INPUT", socket_type="NodeSocketString")

    def add(idname, x, y):
        node = tree.nodes.new(idname)
        node.location = (x, y)
        node.select = False
        return node

    output = add("NodeGroupOutput", 800, 160)
    source = add("NodeGroupInput", 0, 160)
    set_radius = add("GeometryNodeSetCurveRadius", 600, 160)
    layer = add("GeometryNodeInputNamedLayerSelection", 200, 100)
    radius = add("GeometryNodeInputRadius", 0, 0)
    total = add("ShaderNodeMath", 200, 0)
    total.operation = "ADD"
    clamp = add("ShaderNodeClamp", 400, 0)

    def socket(sockets, identifier):
        return next(s for s in sockets if s.identifier == identifier)

    socket(clamp.inputs, "Max").default_value = FLT_MAX
    for a, out, b, into in (
        (source, "Socket_0", set_radius, "Curve"),
        (set_radius, "Curve", output, "Socket_1"),
        (source, "Socket_3", layer, "Name"),
        (layer, "Selection", set_radius, "Selection"),
        (source, "Socket_2", total, "Value"),
        (radius, "Radius", total, "Value_001"),
        (total, "Value", clamp, "Value"),
        (clamp, "Result", set_radius, "Radius"),
    ):
        tree.links.new(socket(a.outputs, out), socket(b.inputs, into), handle_dynamic_sockets=False)
    return tree


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    trees = {auto_smooth(), realize_instances(), offset_radius()}
    for name, (kind, nodes) in TREES.items():
        tree = bpy.data.node_groups.new(name, kind)
        for idname in nodes:
            node = tree.nodes.new(idname)
            assert node.bl_idname == idname
        trees.add(tree)
    bpy.data.libraries.write(out, trees, fake_user=False, compress=True)


main()
