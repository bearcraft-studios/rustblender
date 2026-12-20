# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes a small file with every kind of object, modifier, constraint, physics and data-block, for
the tests that read values through RNA.

    blender.exe -b --factory-startup --python make_everything.py -- OUT.blend
"""

import sys

import bpy

bpy.context.preferences.filepaths.use_file_compression = True
scene = bpy.context.scene
coll = scene.collection.children[0]
D = bpy.data
made = []


def add(name, data, parent=None, place=None):
    ob = D.objects.new(name, data)
    (place or coll).objects.link(ob)
    ob.location = (len(made) % 10, len(made) // 10, 0)
    ob.parent = parent
    made.append(ob)
    return ob


def tries(what, f, *args, **kw):
    """What this build can't make is told, not hidden."""
    try:
        return f(*args, **kw)
    except Exception as e:
        print("left out:", what, type(e).__name__, str(e).splitlines()[0][:120])


def quad(name):
    me = D.meshes.new(name)
    me.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (0, 0, 1), (1, 0, 1)], [], [(0, 1, 2, 3), (0, 1, 5, 4)])
    me.update()
    return me


# Meshes: attributes, shape keys, vertex groups, materials.
me = quad("Full")
full = add("Full", me)
me.uv_layers.new(name="UVMap")
me.uv_layers.new(name="Second")
me.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
me.color_attributes.new("Bytes", "BYTE_COLOR", "CORNER")
for kind in ("FLOAT", "INT", "FLOAT_VECTOR", "FLOAT_COLOR", "BYTE_COLOR", "STRING", "BOOLEAN", "FLOAT2", "INT8", "INT16_2D",
             "INT32_2D", "QUATERNION", "FLOAT4X4"):
    tries(kind, me.attributes.new, "a_" + kind.lower(), kind, "POINT")
for domain in ("EDGE", "FACE", "CORNER"):
    me.attributes.new("d_" + domain.lower(), "FLOAT", domain)
me.polygons[1].use_smooth = True
me.edges[0].use_edge_sharp = True
me.edges[1].use_seam = True
me.vertices[2].select = False
for g in ("Group", "Second"):
    full.vertex_groups.new(name=g).add([0, 1], 0.5, "REPLACE")
full.vertex_groups[1].lock_weight = True
for k in ("Basis", "Key 1", "Key 2"):
    full.shape_key_add(name=k)
me.shape_keys.key_blocks[1].value = 0.25
me.shape_keys.key_blocks[2].slider_max = 2
full.active_shape_key_index = 1

# Materials.
for name in ("Principled", "Glass", "Emit"):
    ma = D.materials.new(name)
    me.materials.append(ma)
    nt = ma.node_tree
    if name != "Principled":
        out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"), None) or nt.nodes.new("ShaderNodeOutputMaterial")
        sh = nt.nodes.new("ShaderNodeBsdfGlass" if name == "Glass" else "ShaderNodeEmission")
        nt.links.new(sh.outputs[0], out.inputs[0])
D.materials["Glass"].surface_render_method = "BLENDED"
full.material_slots[2].link = "OBJECT"
full.material_slots[2].material = D.materials["Principled"]
full.active_material_index = 1

# Every node a material, a world, the compositor, geometry nodes and texture nodes can have.
groups = {}
for kind in ("ShaderNodeTree", "CompositorNodeTree", "GeometryNodeTree", "TextureNodeTree"):
    g = groups[kind] = D.node_groups.new(kind, kind)
    if kind == "GeometryNodeTree":
        g.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
        g.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    panel = g.interface.new_panel("Panel", description="A panel")
    for s in ("Float", "Vector", "Color"):
        g.interface.new_socket(s, in_out="INPUT", socket_type="NodeSocket" + s, parent=panel)
    n = 0
    for t in sorted(dir(bpy.types)):
        if "Node" not in t or t.endswith("Tree"):
            continue
        try:
            node = g.nodes.new(t)
        except Exception:  # not of this tree
            continue
        node.location = (200 * (n % 20), -300 * (n // 20))
        n += 1
    print(kind, n, "nodes")

# The other kinds of objects.
cu = D.curves.new("Curve", "CURVE")
cu.dimensions = "3D"
cu.bevel_depth = 0.1
for t in ("POLY", "BEZIER", "NURBS"):
    sp = cu.splines.new(t)
    (sp.bezier_points if t == "BEZIER" else sp.points).add(3)
curve = add("Curve", cu)
su = D.curves.new("Surface", "SURFACE")
surface = add("Surface", su)
text = D.curves.new("Text", "FONT")
text.body = "Every kind\nof text"
text.body_format[0].use_bold = True
font = add("Text", text)
mb = D.metaballs.new("Meta")
for t in ("BALL", "CAPSULE", "PLANE", "ELLIPSOID", "CUBE"):
    mb.elements.new(type=t)
meta = add("Meta", mb)
hair = tries("hair curves", D.hair_curves.new, "Hair")
if hair:
    hair.add_curves([3, 4])
    hairs = add("Hair", hair)
points = tries("point cloud", D.pointclouds.new, "Points")
if points:
    tries("points", points.resize, 5)
    add("Points", points)
add("Volume", D.volumes.new("Volume"))
gp = D.grease_pencils.new("Pencil")
for name in ("Lines", "Fills"):
    layer = gp.layers.new(name)
    frame = layer.frames.new(1)
    frame.drawing.add_strokes([3, 2])
gpm = D.materials.new("Ink")
D.materials.create_gpencil_data(gpm)
gp.materials.append(gpm)
pencil = add("Pencil", gp)
lattice = add("Lattice", D.lattices.new("Lattice"))
lattice.data.points_u = 3
lattice.shape_key_add(name="Basis")
for t in ("POINT", "SUN", "SPOT", "AREA"):
    add("Light " + t, D.lights.new(t, t))
for t in ("SPHERE", "PLANE", "VOLUME"):
    add("Probe " + t, D.lightprobes.new(t, t))
for t in ("PERSP", "ORTHO", "PANO"):
    cam = D.cameras.new(t)
    cam.type = t
    cam.show_background_images = True
    cam.background_images.new()
    camera = add("Camera " + t, cam)
scene.camera = camera
add("Speaker", D.speakers.new("Speaker"))
for t in ("PLAIN_AXES", "ARROWS", "SINGLE_ARROW", "CIRCLE", "CUBE", "SPHERE", "CONE", "IMAGE"):
    e = add("Empty " + t, None)
    e.empty_display_type = t
img = D.images.new("Generated", 8, 4, float_buffer=True)
img.generated_type = "COLOR_GRID"
tiled = D.images.new("Tiled", 4, 4, tiled=True)
tiled.tiles.new(1002, label="second")
packed = D.images.new("Packed", 2, 2)
packed.pack()
e.data = img
inst = add("Instance", None)
inst.instance_type = "COLLECTION"
inst.instance_collection = D.collections.new("Instanced")
add("In instance", quad("Instanced"), place=inst.instance_collection)

# An armature with bones, bone collections, a pose and every constraint.
arm = D.armatures.new("Armature")
rig = add("Armature", arm)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
last = None
for i in range(3):
    b = arm.edit_bones.new(f"Bone.{i:03}")
    b.head, b.tail, b.parent, b.use_connect = (0, 0, i), (0, 0, i + 1), last, i == 1
    last = b
bpy.ops.object.mode_set(mode="OBJECT")
bc = arm.collections.new("Bones")
bc.assign(arm.bones[0])
arm.collections.new("Child", parent=bc)
arm.collections.active = bc
rig.pose.bones[1].rotation_mode = "XYZ"
rig.pose.bones[1].color.palette = "THEME03"
holder = add("Constraints", None)
aim = add("Target", quad("Target"))  # follows nothing, so nothing goes in circles
aim.vertex_groups.new(name="Group")
for t in bpy.types.Constraint.bl_rna.properties["type"].enum_items.keys():
    for owner in (holder, rig.pose.bones[2]):
        c = tries("constraint " + t, owner.constraints.new, t)
        if c and hasattr(c, "target") and t != "ARMATURE":
            c.target = aim
            if hasattr(c, "subtarget"):
                c.subtarget = "Group"
full.parent = rig
full.parent_type = "BONE"
full.parent_bone = "Bone.001"

# Every modifier, on the kinds of objects that take it.
for ob, name in ((D.objects["Full"], "mesh"), (curve, "curve"), (lattice, "lattice"), (pencil, "pencil")):
    to = add("Modifiers " + name, ob.data.copy())
    for t in bpy.types.Modifier.bl_rna.properties["type"].enum_items.keys():
        try:
            m = to.modifiers.new(t.title(), t)
        except Exception:
            continue
        if m:
            m.show_viewport = False  # nothing of it is needed
            if t == "NODES":
                m.node_group = groups["GeometryNodeTree"]
    print("modifiers on", name, len(to.modifiers))
for t in ("FX_BLUR", "FX_COLORIZE", "FX_FLIP", "FX_GLOW", "FX_PIXEL", "FX_RIM", "FX_SHADOW", "FX_SWIRL", "FX_WAVE"):
    tries(t, pencil.shader_effects.new, t, t)

# Physics.
bpy.context.view_layer.objects.active = None
phys = add("Physics", quad("Physics"))
bpy.context.view_layer.objects.active = phys
phys.select_set(True)
for t in ("COLLISION", "CLOTH", "SOFT_BODY", "FLUID", "DYNAMIC_PAINT", "PARTICLE_SYSTEM"):
    m = tries(t, phys.modifiers.new, t, t)
phys.modifiers["FLUID"].fluid_type = "DOMAIN"
flow = add("Flow", quad("Flow"))
flow.modifiers.new("Fluid", "FLUID").fluid_type = "FLOW"
effector = add("Effector", quad("Effector"))
effector.modifiers.new("Fluid", "FLUID").fluid_type = "EFFECTOR"
hairy = add("Particles", quad("Particles"))
hairy.modifiers.new("Hair", "PARTICLE_SYSTEM")
hairy.particle_systems[0].settings.type = "HAIR"
with bpy.context.temp_override(object=phys, active_object=phys):
    tries("rigid body world", bpy.ops.rigidbody.world_add)
    tries("rigid body", bpy.ops.rigidbody.object_add)
    tries("force field", bpy.ops.object.forcefield_toggle)
with bpy.context.temp_override(object=e, active_object=e):
    tries("rigid body constraint", bpy.ops.rigidbody.constraint_add)

# Data without objects.
for t in bpy.types.Texture.bl_rna.properties["type"].enum_items.keys():
    tries("texture " + t, D.textures.new, "Tex " + t, t)
D.textures["Tex WOOD"].use_color_ramp = True
ls = D.linestyles.new("Line Style")
for k in ("color_modifiers", "alpha_modifiers", "thickness_modifiers", "geometry_modifiers"):
    mods = getattr(ls, k)
    for t in mods.bl_rna.functions["new"].parameters["type"].enum_items.keys():
        tries(k + t, mods.new, t, t)
mask = D.masks.new("Mask")
layer = mask.layers.new(name="Layer")
layer.splines.new().points.add(3)
D.texts.new("Script").write("print('here')\nprint('there')\n")
pal = D.palettes.new("Colors")
pal.colors.new().color = (1, 0.5, 0.25)
for mode in ("SCULPT", "VERTEX_PAINT", "WEIGHT_PAINT", "TEXTURE_PAINT"):
    D.brushes.new("Brush " + mode, mode=mode)
D.particles.new("Loose").physics_type = "BOIDS"

# The scene: view layers, markers, keys, a sequence, the physics world, time.
layer = scene.view_layers.new("Second layer")
layer.aovs.add().name = "AOV"
layer.lightgroups.add(name="Lights")
layer.freestyle_settings.linesets.new("Lines")
scene.render.use_freestyle = True
scene.timeline_markers.new("Marker", frame=7)
scene.frame_set(12)
scene.use_preview_range = True
scene.frame_preview_end = 100
scene.render.use_multiview = True
scene.render.use_stamp = True
scene.use_gravity = False
other = D.scenes.new("Other")
other.render.engine = "CYCLES" if "CYCLES" in str(bpy.types.RenderSettings.bl_rna) else other.render.engine
other.render.image_settings.file_format = "JPEG"
ks = scene.keying_sets.new(idname="Keys", name="Keys")
ks.paths.add(full, "location")
for i in range(3):
    full.keyframe_insert("location", frame=1 + i * 10)
drv = phys.driver_add("location", 2).driver
v = drv.variables.new()
v.targets[0].id = full
v.targets[0].data_path = "location.x"
drv.expression = "var * 2"
track = full.animation_data.nla_tracks.new()
track.strips.new("Strip", 40, full.animation_data.action)
ed = scene.sequence_editor_create()
for i, t in enumerate(("COLOR", "ADJUSTMENT", "TEXT")):
    st = ed.strips.new_effect(t.title(), t, channel=i + 1, frame_start=1, length=30)
for t in bpy.types.StripModifier.bl_rna.properties["type"].enum_items.keys():
    tries("strip modifier " + t, st.modifiers.new, t, t)
ed.active_strip = st
world = scene.world
world.mist_settings.use_mist = True
full["custom"] = 1.5
full["words"] = "text"
full["many"] = [1, 2, 3]
scene.tool_settings.use_snap = True
scene.cursor.rotation_mode = "AXIS_ANGLE"
scene.cursor.rotation_axis_angle = (1, 0, 1, 0)

for ob in list(scene.objects):
    ob.select_set(ob is full)
bpy.context.view_layer.objects.active = full
# What nothing uses is kept by a user of its own.
for k in ("materials", "node_groups", "textures", "linestyles", "masks", "texts", "palettes", "particles", "images", "brushes"):
    for x in getattr(D, k):
        if not x.users:
            x.use_fake_user = True
# Where the maker's own files are is nobody's business.
for screen in D.screens:
    for area in screen.areas:
        for space in area.spaces:
            if space.type == "FILE_BROWSER" and space.params:
                space.params.directory = b"/" * 400  # over the old text, which stays behind a shorter one
                space.params.directory = b"//"
path = sys.argv[sys.argv.index("--") + 1]
bpy.ops.wm.save_as_mainfile(filepath=path, compress=True, check_existing=False)
print("wrote", len(D.objects), "objects")
