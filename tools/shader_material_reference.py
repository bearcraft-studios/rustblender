# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Materials for the code EEVEE makes of nodes, and Blender's own code for them: materials.blend and
materials.json, which crates/nodes/tests/material_texts.rs reads.

    cd WORK_FOLDER
    blender -b --factory-startup --debug-gpu-shader-source "MA*" --python shader_material_reference.py -- OUT_FOLDER

In a folder of no one's, as make_test_blends.py says. Blender writes each shader into WORK_FOLDER/Shaders as it
goes to the driver; the parts made from a material's nodes are kept, the rest is deleted.

For each shader node there are up to five materials: `_all` (as added, each output in use), `_changed` (other
numbers in its inputs), `_linked` (every input linked), `_muted` (the same, muted) and `_modes` (every item of
every menu, inputs linked).
What is not a node's own (groups, muting, reroutes, zones, bump, several of one kind) follows by hand.
"""

import json
import os
import re
import sys

import bpy

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import neutral_folders  # noqa: E402

OUT = sys.argv[sys.argv.index("--") + 1]
SKIP = {
    "ShaderNodeGroup", "ShaderNodeCustomGroup", "ShaderNodeScript", "ShaderNodeOutputLineStyle", "ShaderNodeUVAlongStroke",
    "ShaderNodeOutputWorld", "ShaderNodeOutputLight", "ShaderNodeOutputMaterial",
    "ShaderNodeLightIterInternalInput", "ShaderNodeLightIterInternalOutput",  # Blender adds these itself.
}
EXTRA = [
    "FunctionNodeInputBool", "FunctionNodeInputInt", "FunctionNodeInputVector", "FunctionNodeBooleanMath",
    "FunctionNodeIntegerMath", "FunctionNodeGetVectorComponent", "GeometryNodeInputSceneTime",
]
NOT_MODES = {"color_tag", "warning_propagation", "subsurface_method_legacy"}

# What a shader of a material is for, as its name says after the material's.
KINDS = "capture|deferred|depth|forward|occupancy|planar|prepass|shadow|volume"

materials = []


class Maker:
    """One material: its tree, and the shader everything is added to."""

    def __init__(self, name, tree=None):
        if tree is None:
            self.material = bpy.data.materials.new(name)
            self.material.use_nodes = True
            materials.append(self.material)
            tree = self.material.node_tree
        self.tree = tree
        tree.nodes.clear()
        self.output = self.new("ShaderNodeOutputMaterial")
        self.surface = None
        self.volume = None
        self.count = 0

    def new(self, idname):
        return self.tree.nodes.new(idname)

    def link(self, a, b):
        self.tree.links.new(a, b)

    def use(self, socket):
        """Adds an output to what the material shows."""
        if socket.type == "SHADER":
            is_volume = "Volume" in socket.node.bl_idname
            name = "volume" if is_volume else "surface"
            shader = socket
        else:
            name = "surface"
            emission = self.new("ShaderNodeEmission")
            self.link(socket, emission.inputs["Color"])
            shader = emission.outputs[0]
        before = getattr(self, name)
        if before is not None:
            add = self.new("ShaderNodeAddShader")
            self.link(before, add.inputs[0])
            self.link(shader, add.inputs[1])
            shader = add.outputs[0]
        setattr(self, name, shader)

    def own(self):
        """An attribute no other material reads: Blender makes one shader for all materials whose code is the same,
        and writes it under the name of the first alone."""
        node = self.new("ShaderNodeAttribute")
        node.attribute_name = f"m{materials.index(self.material)}"
        return node.outputs["Color"]

    def done(self):
        self.use(self.own())
        if self.surface:
            self.link(self.surface, self.output.inputs["Surface"])
        if self.volume:
            self.link(self.volume, self.output.inputs["Volume"])

    def source(self, socket):
        """A value no one knows before the shader runs."""
        self.count += 1
        if socket.type == "SHADER":
            node = self.new("ShaderNodeEmission")
            node.inputs["Strength"].default_value = self.count
            return node.outputs[0]
        node = self.new("ShaderNodeAttribute")
        node.attribute_name = f"a{self.count % 5}"
        return node.outputs[{"RGBA": "Color", "VECTOR": "Vector"}.get(socket.type, "Fac")]

    def link_inputs(self, node):
        for socket in node.inputs:
            if socket.enabled and socket.type not in {"STRING", "MENU"} and not socket.is_linked:
                self.link(self.source(socket), socket)

    def use_all(self, node):
        for socket in node.outputs:
            if socket.enabled and socket.type not in {"STRING", "MENU"}:
                self.use(socket)


def change(node):
    """Other numbers than the first ones."""
    for index, socket in enumerate(node.inputs):
        value = 0.1 + 0.05 * (index % 12)
        if not hasattr(socket, "default_value"):
            continue
        if socket.type == "VALUE":
            socket.default_value = value
        elif socket.type == "INT":
            socket.default_value = index + 2
        elif socket.type == "BOOLEAN":
            socket.default_value = not socket.default_value
        elif socket.type == "RGBA":
            socket.default_value = (value, 0.5, 0.25, 0.75)
        elif socket.type == "VECTOR":
            socket.default_value = [value, 0.5, -0.25, 1.5][: len(socket.default_value)]


def images():
    plain = bpy.data.images.new("plain", 4, 4)
    premul = bpy.data.images.new("premul", 4, 4, alpha=True)
    premul.alpha_mode = "PREMUL"
    data = bpy.data.images.new("data", 4, 4, is_data=True)
    ignored = bpy.data.images.new("ignored", 4, 4)
    ignored.alpha_mode = "NONE"
    tiled = bpy.data.images.new("tiled", 4, 4, tiled=True)
    return plain, premul, data, ignored, tiled


def idnames():
    found = set()
    for name in dir(bpy.types):
        kind = getattr(bpy.types, name)
        if name.startswith("ShaderNode") and issubclass(kind, bpy.types.ShaderNode) and name not in SKIP:
            found.add(name)
    return sorted(found) + EXTRA


def menus(node):
    base = set(bpy.types.ShaderNode.bl_rna.properties.keys())
    for prop in node.bl_rna.properties:
        if prop.type == "ENUM" and prop.identifier not in base | NOT_MODES and not prop.is_readonly:
            yield prop


def of_each_node(image):
    probe = bpy.data.materials.new("probe")
    probe.use_nodes = True
    left_out = []
    for idname in idnames():
        try:
            node = probe.node_tree.nodes.new(idname)
        except RuntimeError as error:
            left_out.append(f"{idname}: {error}")
            continue
        if not node.outputs and idname != "ShaderNodeOutputAOV":
            left_out.append(f"{idname}: no outputs")
            continue
        name = re.sub("^(Shader|Function|Geometry)Node", "", idname)
        has_inputs = any(s.enabled and s.type not in {"STRING", "MENU"} for s in node.inputs)
        items = [(p.identifier, i.identifier) for p in menus(node) for i in p.enum_items]
        print("NODE", idname, items)

        def prepare(maker):
            new = maker.new(idname)
            if hasattr(new, "image"):
                new.image = image
            if idname in {"ShaderNodeAttribute", "ShaderNodeOutputAOV"}:
                setattr(new, "attribute_name" if idname == "ShaderNodeAttribute" else "aov_name", "thing")
            return new

        variants = ["all"] + (["changed", "linked", "muted"] if has_inputs else []) + (["modes"] if items else [])
        for variant in variants:
            maker = Maker(f"{name}_{variant}")
            if variant != "modes":
                new = prepare(maker)
                if variant == "changed":
                    change(new)
                if variant in {"linked", "muted"}:
                    maker.link_inputs(new)
                new.mute = variant == "muted"
                maker.use_all(new)
            else:
                for prop, item in items:
                    new = prepare(maker)
                    try:
                        setattr(new, prop, item)
                    except TypeError:
                        maker.tree.nodes.remove(new)
                        continue
                    maker.link_inputs(new)
                    maker.use_all(new)
            maker.done()
    bpy.data.materials.remove(probe)
    return left_out


def group(name, build):
    tree = bpy.data.node_groups.new(name, "ShaderNodeTree")
    build(tree)
    return tree


def by_hand(plain, premul, data, ignored, tiled):
    # Images: each alpha mode, with and without the alpha in use, tiles, and one read twice.
    for image in (plain, premul, data, ignored, tiled):
        for alpha in (False, True):
            m = Maker(f"image_{image.name}_{'alpha' if alpha else 'color'}")
            node = m.new("ShaderNodeTexImage")
            node.image = image
            m.use(node.outputs["Color"])
            if alpha:
                m.use(node.outputs["Alpha"])
            m.done()
    m = Maker("image_tiled_cubic")
    node = m.new("ShaderNodeTexImage")
    node.image, node.interpolation = tiled, "Cubic"
    m.use(node.outputs["Color"])
    m.done()
    m = Maker("image_shared")
    for image in (plain, tiled, plain):
        node = m.new("ShaderNodeTexImage")
        node.image = image
        m.use(node.outputs["Color"])
    m.done()

    # Groups: numbers in and out, one inside another, a muted one, one without outputs in use.
    def inner(tree):
        tree.interface.new_socket("Color", in_out="INPUT", socket_type="NodeSocketColor")
        tree.interface.new_socket("Amount", in_out="INPUT", socket_type="NodeSocketFloat").default_value = 0.4
        tree.interface.new_socket("Out", in_out="OUTPUT", socket_type="NodeSocketColor")
        i, o = tree.nodes.new("NodeGroupInput"), tree.nodes.new("NodeGroupOutput")
        invert = tree.nodes.new("ShaderNodeInvert")
        tree.links.new(i.outputs["Color"], invert.inputs["Color"])
        tree.links.new(i.outputs["Amount"], invert.inputs["Fac"])
        tree.links.new(invert.outputs[0], o.inputs["Out"])

    inner_tree = group("inner", inner)

    def outer(tree):
        tree.interface.new_socket("Factor", in_out="INPUT", socket_type="NodeSocketFloat").default_value = 0.7
        tree.interface.new_socket("BSDF", in_out="OUTPUT", socket_type="NodeSocketShader")
        i, o = tree.nodes.new("NodeGroupInput"), tree.nodes.new("NodeGroupOutput")
        a, b = (tree.nodes.new("ShaderNodeGroup") for _ in range(2))
        a.node_tree = b.node_tree = inner_tree
        tree.links.new(i.outputs[0], a.inputs["Color"])
        tree.links.new(a.outputs[0], b.inputs["Color"])
        tree.links.new(i.outputs[0], b.inputs["Amount"])
        bsdf = tree.nodes.new("ShaderNodeBsdfDiffuse")
        tree.links.new(b.outputs[0], bsdf.inputs["Color"])
        tree.links.new(bsdf.outputs[0], o.inputs["BSDF"])

    outer_tree = group("outer", outer)
    for variant in ("unlinked", "linked", "muted"):
        m = Maker(f"group_{variant}")
        for tree in (inner_tree, outer_tree):
            node = m.new("ShaderNodeGroup")
            node.node_tree = tree
            if variant != "unlinked":
                m.link_inputs(node)
            node.mute = variant == "muted"
            m.use(node.outputs[0])
        m.done()

    # Muted nodes, a muted link and reroutes.
    m = Maker("muted")
    for idname in ("ShaderNodeInvert", "ShaderNodeMath", "ShaderNodeVectorMath", "ShaderNodeMix", "ShaderNodeBump"):
        node = m.new(idname)
        m.link_inputs(node)
        node.mute = True
        m.use(next(s for s in node.outputs if s.enabled))
    m.done()
    m = Maker("muted_link")
    node = m.new("ShaderNodeInvert")
    m.link_inputs(node)
    node.inputs["Color"].links[0].is_muted = True
    m.use(node.outputs[0])
    m.done()
    m = Maker("reroutes")
    node, first, second = m.new("ShaderNodeInvert"), m.new("NodeReroute"), m.new("NodeReroute")
    m.link(m.source(node.inputs["Color"]), first.inputs[0])
    m.link(first.outputs[0], second.inputs[0])
    m.link(second.outputs[0], node.inputs["Color"])
    m.use(node.outputs[0])
    m.use(first.outputs[0])
    m.done()

    # Values of one type linked to another.
    m = Maker("conversions")
    for idname, sockets in (("ShaderNodeMath", 1), ("ShaderNodeInvert", 2), ("ShaderNodeVectorMath", 1)):
        for output in ("Color", "Vector", "Fac"):
            node, attribute = m.new(idname), m.new("ShaderNodeAttribute")
            attribute.attribute_name = "b"
            m.link(attribute.outputs[output], node.inputs[sockets - 1])
            m.use(next(s for s in node.outputs if s.enabled))
    m.done()

    # Repeat zones, once with a number that is known (unrolled) and once without (kept).
    for name, known in (("repeat_known", True), ("repeat_unknown", False), ("repeat_zero", True)):
        m = Maker(name)
        a, b = m.new("GeometryNodeRepeatInput"), m.new("GeometryNodeRepeatOutput")
        a.pair_with_output(b)
        b.repeat_items.clear()
        b.repeat_items.new("FLOAT", "Value")
        b.repeat_items.new("RGBA", "Color")
        math, invert = m.new("ShaderNodeMath"), m.new("ShaderNodeInvert")
        math.inputs[1].default_value = 0.3
        m.link(a.outputs["Value"], math.inputs[0])
        m.link(math.outputs[0], b.inputs["Value"])
        m.link(a.outputs["Color"], invert.inputs["Color"])
        m.link(invert.outputs[0], b.inputs["Color"])
        m.link(m.source(math.inputs[0]), a.inputs["Value"])
        a.inputs["Iterations"].default_value = 0 if name == "repeat_zero" else 3
        if not known:
            m.link(m.source(math.inputs[0]), a.inputs["Iterations"])
        m.use(b.outputs["Value"])
        m.use(b.outputs["Color"])
        m.done()

    # The weights of joined closures, a closure read as a color, and one inside another's color.
    m = Maker("closures_mixed")
    kinds = ("Emission", "BsdfDiffuse", "BsdfAnisotropic", "BsdfTransparent")
    shaders = [m.new("ShaderNode" + kind).outputs[0] for kind in kinds]
    while len(shaders) > 1:
        mix = m.new("ShaderNodeMixShader" if len(shaders) % 2 == 0 else "ShaderNodeAddShader")
        for socket in reversed([s for s in mix.inputs if s.type == "SHADER"]):
            m.link(shaders.pop(), socket)
        shaders.insert(0, mix.outputs[0])
    m.use(shaders[0])
    m.done()
    for name, factor in (("mix_none", 0.0), ("mix_full", 1.0)):
        m = Maker(name)
        mix = m.new("ShaderNodeMixShader")
        mix.inputs[0].default_value = factor
        for kind, socket in zip(kinds, mix.inputs[1:]):
            m.link(m.new("ShaderNode" + kind).outputs[0], socket)
        m.use(mix.outputs[0])
        m.done()
    m = Maker("shader_to_rgb")
    diffuse, first, glossy, second = (
        m.new("ShaderNode" + k) for k in ("BsdfDiffuse", "ShaderToRGB", "BsdfAnisotropic", "ShaderToRGB")
    )
    m.link(diffuse.outputs[0], first.inputs[0])
    m.link(first.outputs[0], glossy.inputs["Color"])
    m.link(glossy.outputs[0], second.inputs[0])
    m.use(second.outputs[0])
    m.use(diffuse.outputs[0])
    m.done()

    # Light by light: what one light gives is worked out in a zone Blender puts around these nodes.
    m = Maker("custom_lighting")
    for mode in ("DIFFUSE", "GLOSSY"):
        light, info, shadow, attribute, transform, gain = (
            m.new("ShaderNode" + k)
            for k in ("LightEvaluation", "LightInfo", "ShadowRaycast", "Attribute", "VectorTransform", "LightAccumulation")
        )
        light.mode = mode
        attribute.attribute_type, attribute.attribute_name = "LIGHT", "energy"
        transform.convert_from, transform.convert_to = "WORLD", "LIGHT"
        m.link(light.outputs["Direction"], transform.inputs[0])
        m.link(light.outputs["Factor"], gain.inputs["Diffuse Light"])
        m.link(shadow.outputs["Color"], gain.inputs["Diffuse Color"])
        m.link(info.outputs[0], gain.inputs["Glossy Light"])
        m.link(attribute.outputs["Color"], gain.inputs["Glossy Color"])
        m.link(transform.outputs[0], gain.inputs["Transmission Light"])
        m.use(gain.outputs[0])
    m.done()

    # Bump maps: from a texture, one in another's normal, and the height from the place itself.
    m = Maker("bump")
    noise, a, b, bsdf, coord = (
        m.new(k)
        for k in ("ShaderNodeTexNoise", "ShaderNodeBump", "ShaderNodeBump", "ShaderNodeBsdfPrincipled", "ShaderNodeTexCoord")
    )
    b.invert = True
    m.link(noise.outputs[0], a.inputs["Height"])
    m.link(coord.outputs["UV"], b.inputs["Height"])
    m.link(a.outputs[0], b.inputs["Normal"])
    m.link(b.outputs[0], bsdf.inputs["Normal"])
    m.use(bsdf.outputs[0])
    m.done()

    # Displacement, thickness, and two outputs of which one is active.
    for method in ("BUMP", "DISPLACEMENT", "BOTH"):
        m = Maker(f"displacement_{method.lower()}")
        m.material.displacement_method = method
        node, noise = m.new("ShaderNodeDisplacement"), m.new("ShaderNodeTexNoise")
        m.link(noise.outputs[0], node.inputs["Height"])
        m.link(node.outputs[0], m.output.inputs["Displacement"])
        m.use(m.new("ShaderNodeBsdfDiffuse").outputs[0])
        m.done()
    m = Maker("thickness")
    m.link(m.source(m.output.inputs["Thickness"]), m.output.inputs["Thickness"])
    m.use(m.new("ShaderNodeBsdfGlass").outputs[0])
    m.done()
    m = Maker("two_outputs")
    m.use(m.new("ShaderNodeBsdfDiffuse").outputs[0])
    m.done()
    other = m.new("ShaderNodeOutputMaterial")
    other.target = "EEVEE"
    emission = m.new("ShaderNodeEmission")
    m.link(m.own(), emission.inputs["Color"])
    m.link(emission.outputs[0], other.inputs["Surface"])
    m = Maker("empty")

    # The kinds of attributes, a ramp with more stops, curves with other points.
    m = Maker("attributes")
    for kind in ("GEOMETRY", "OBJECT", "INSTANCER", "VIEW_LAYER"):
        for name in ("color", "temperature", "a b", "\u00e4"):
            node = m.new("ShaderNodeAttribute")
            node.attribute_type, node.attribute_name = kind, name
            m.use(node.outputs["Color"])
    m.done()
    m = Maker("ramps")
    for mode in ("RGB", "HSV", "HSL"):
        for interpolation in ("LINEAR", "EASE", "B_SPLINE", "CARDINAL", "CONSTANT"):
            node = m.new("ShaderNodeValToRGB")
            node.color_ramp.color_mode, node.color_ramp.interpolation = mode, interpolation
            if mode != "RGB":
                node.color_ramp.elements.new(0.3).color = (1.0, 0.2, 0.1, 1.0)
            m.link_inputs(node)
            m.use(node.outputs[0])
    m.done()
    m = Maker("curves")
    for idname in ("ShaderNodeFloatCurve", "ShaderNodeVectorCurve", "ShaderNodeRGBCurve"):
        node = m.new(idname)
        node.mapping.curves[0].points.new(0.4, 0.8)
        node.mapping.update()
        m.link_inputs(node)
        m.use(node.outputs[0])
    m.done()
    m = Maker("texture_mapping")
    node = m.new("ShaderNodeTexNoise")
    node.texture_mapping.translation = (1.0, 2.0, 3.0)
    node.texture_mapping.use_min = True
    m.use(node.outputs[0])
    m.done()

    # Nodes whose inputs are all known, which are worked out before the shader is made.
    m = Maker("known_values")
    value, math, vector, separate = (
        m.new("ShaderNode" + k) for k in ("Value", "Math", "VectorMath", "SeparateXYZ")
    )
    value.outputs[0].default_value = 0.35
    m.link(value.outputs[0], math.inputs[0])
    m.link(math.outputs[0], vector.inputs[0])
    m.link(vector.outputs[0], separate.inputs[0])
    m.use(separate.outputs[1])
    m.done()


def in_scene():
    """One face for each material."""
    count = len(materials)
    mesh = bpy.data.meshes.new("faces")
    vertices, faces = [], []
    for i in range(count):
        x, y = i % 32, i // 32
        faces.append([len(vertices) + k for k in range(4)])
        vertices += [(x, y, 0), (x + 1, y, 0), (x + 1, y + 1, 0), (x, y + 1, 0)]
    mesh.from_pydata(vertices, [], faces)
    mesh.uv_layers.new(name="UVMap")
    for i, material in enumerate(materials):
        mesh.materials.append(material)
        mesh.polygons[i].material_index = i
    scene = bpy.context.scene
    for old in list(scene.objects):
        if old.type != "CAMERA":
            bpy.data.objects.remove(old)
    scene.collection.objects.link(bpy.data.objects.new("faces", mesh))
    camera = scene.camera
    camera.location, camera.rotation_euler = (16, 16, 60), (0, 0, 0)
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = scene.render.resolution_y = 64
    scene.eevee.taa_render_samples = 1


def read_texts():
    """The parts of each material's fragment shader that come from its nodes."""
    texts, folder = {}, "Shaders"
    names = {m.name for m in materials}
    files = sorted(os.listdir(folder))
    for name in sorted(names):
        found = [f for f in files if re.match(rf"MA{name}_({KINDS})\w*_(fragment|vertex)\.glsl$", f)]
        parts = {}
        for file in sorted(found, key=lambda f: (f.endswith("_vertex.glsl"), f)):
            with open(os.path.join(folder, file), encoding="utf8", errors="replace") as handle:
                text = handle.read()
            here = {}
            match = re.search(r"^struct NodeTree \{\n(.*?)^\};", text, flags=re.S | re.M)
            if match:
                here["struct"] = match[1]
            match = re.search(r"^void attrib_load\(\w+ domain\)\{\n(.*?)^\}", text, flags=re.S | re.M)
            if match and match[1]:
                here["attributes"] = match[1]
            head = r"^(?:Closure|float3?) ((?:nodetree|ntree)_\w+)\([^;{]*\)\s*\{\n(.*?)^\}"
            here.update((f[1], f[2]) for f in re.finditer(head, text, flags=re.S | re.M))
            for key, value in here.items():
                parts.setdefault(key, value)
        texts[name] = parts
    return texts


def main():
    work = os.getcwd()
    neutral_folders.check(OUT, work)
    bpy.ops.wm.read_factory_settings(use_empty=False)
    pictures = images()
    left_out = of_each_node(pictures[0])
    by_hand(*pictures)
    in_scene()
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, "materials.blend"), compress=True)
    bpy.context.scene.render.filepath = os.path.join(work, "picture.png")
    bpy.ops.render.render(write_still=True)
    texts = read_texts()
    with open(os.path.join(OUT, "materials.json"), "w", encoding="utf8", newline="\n") as handle:
        json.dump({"left_out": left_out, "materials": texts}, handle, indent=0, sort_keys=True, ensure_ascii=False)
        handle.write("\n")
    print("MATERIALS", len(texts), "without text", [n for n, t in texts.items() if "nodetree_surface" not in t])
    print("LEFT OUT", left_out)


main()
