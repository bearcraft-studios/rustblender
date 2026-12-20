# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""The test scene for relations of every kind: constraints, armatures, modifiers, physics, node groups, the
sequencer and cycles. Made by depsgraph_reference.py."""

import math

import bpy


def make_relations():
    from __main__ import driver, empty, keys, link, mesh_object

    scene = bpy.context.scene
    target = empty("Target", loc=(1, 2, 3))
    keys(target, "location", [(1, (0, 0, 0)), (30, (4, -2, 0.5))])
    # An armature with constraints on bones, inverse kinematics and drivers.
    arm = bpy.data.armatures.new("Armature")
    rig = link(bpy.data.objects.new("Rig", arm))
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    previous = None
    for i in range(5):
        bone = arm.edit_bones.new("Bone.%d" % i)
        bone.head, bone.tail = (0, i, 0), (0, i + 1, 0.1)
        bone.parent, bone.use_connect = previous, previous is not None
        bone.bbone_segments = 3 if i == 2 else 1
        previous = bone
    for name in ("Pole", "Goal", "Free"):
        bone = arm.edit_bones.new(name)
        bone.head, bone.tail = (1, 1, 0), (1, 2, 0)
    bpy.ops.object.mode_set(mode="OBJECT")
    pose = rig.pose.bones
    ik = pose["Bone.4"].constraints.new("IK")
    ik.target, ik.subtarget, ik.pole_target, ik.pole_subtarget, ik.chain_count = rig, "Goal", rig, "Pole", 3
    copy = pose["Bone.0"].constraints.new("COPY_ROTATION")
    copy.target, copy.subtarget = rig, "Free"
    track = pose["Free"].constraints.new("DAMPED_TRACK")
    track.target = target
    action = pose["Goal"].constraints.new("ACTION")
    action.target, action.action = target, target.animation_data.action
    driver(pose["Pole"], "location", 0, "v",
           ("v", "TRANSFORMS", {"id": rig, "bone_target": "Free", "transform_type": "ROT_X"}))
    driver(arm.bones["Bone.2"], "bbone_easein", None, "frame / 10")
    pose["Free"]["custom"] = 1.0
    driver(pose["Goal"], "scale", 1, "v",
           ("v", "SINGLE_PROP", {"id": rig, "data_path": 'pose.bones["Free"]["custom"]'}))
    for k in (1, 30):
        pose["Goal"].location = (k * 0.1, 0, 0)
        pose["Goal"].keyframe_insert("location", frame=k)
    held = mesh_object("Held")
    held.parent, held.parent_type, held.parent_bone = rig, "BONE", "Bone.4"
    # Every object constraint.
    curve = bpy.data.curves.new("Path", "CURVE")
    curve.use_path = True
    spline = curve.splines.new("NURBS")
    spline.points.add(4)
    for i, p in enumerate(spline.points):
        p.co = (i, math.sin(i), 0, 1)
    path = link(bpy.data.objects.new("Path", curve))
    keys(curve, "eval_time", [(1, 0.0), (30, 100.0)])
    surface = mesh_object("Surface")
    for item in bpy.types.Constraint.bl_rna.properties["type"].enum_items:
        kind = item.identifier
        ob = mesh_object("Con." + kind)
        try:
            con = ob.constraints.new(kind)
        except (TypeError, RuntimeError):
            bpy.data.objects.remove(ob)
            continue
        if kind in ("CLAMP_TO", "FOLLOW_PATH"):
            con.target = path
        elif kind in ("SHRINKWRAP", "GEOMETRY_ATTRIBUTE"):
            con.target = surface
        elif kind == "ARMATURE":
            t = con.targets.new()
            t.target, t.subtarget = rig, "Bone.1"
        elif kind == "ACTION":
            con.target, con.action = target, target.animation_data.action
        elif kind in ("COPY_LOCATION", "CHILD_OF"):
            con.target, con.subtarget = rig, "Bone.3"
        elif hasattr(con, "target"):
            con.target = target
    muted = mesh_object("Con.muted").constraints.new("COPY_LOCATION")
    muted.target, muted.mute = target, True
    driver(mesh_object("Con.driven"), "location", 0, "1")
    # Cycles: of constraints and of drivers.
    ring = [empty("Cycle.%d" % i) for i in range(3)]
    for i, ob in enumerate(ring):
        ob.constraints.new("COPY_LOCATION").target = ring[(i + 1) % 3]
    one, two = empty("CycleDrive.0"), empty("CycleDrive.1")
    driver(one, "location", 0, "v", ("v", "TRANSFORMS", {"id": two, "transform_type": "LOC_X"}))
    driver(two, "location", 0, "v", ("v", "TRANSFORMS", {"id": one, "transform_type": "LOC_X"}))
    own = empty("CycleOwn")
    driver(own, "location", 0, "v", ("v", "TRANSFORMS", {"id": own, "transform_type": "LOC_X"}))
    # Every modifier of meshes, with an object, a collection and a texture where it takes one.
    group = bpy.data.collections.new("Cutters")
    scene.collection.children.link(group)
    for i in range(2):
        mesh_object("Cutter.%d" % i, group).location = (i, 0, 0)
    nodes = bpy.data.node_groups.new("Geometry", "GeometryNodeTree")
    nodes.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    nodes.interface.new_socket("Object", in_out="INPUT", socket_type="NodeSocketObject")
    nodes.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    n_in, n_out = nodes.nodes.new("NodeGroupInput"), nodes.nodes.new("NodeGroupOutput")
    info = nodes.nodes.new("GeometryNodeObjectInfo")
    info.inputs[0].default_value = surface
    coll_info = nodes.nodes.new("GeometryNodeCollectionInfo")
    coll_info.inputs[0].default_value = group
    nodes.nodes.new("GeometryNodeInputSceneTime")
    join = nodes.nodes.new("GeometryNodeJoinGeometry")
    nodes.links.new(join.inputs[0], n_in.outputs[0])
    nodes.links.new(join.inputs[0], info.outputs["Geometry"])
    nodes.links.new(join.inputs[0], coll_info.outputs[0])
    nodes.links.new(n_out.inputs[0], join.outputs[0])
    lattice = link(bpy.data.objects.new("Lattice", bpy.data.lattices.new("Lattice")))
    texture = bpy.data.textures.new("Clouds", "CLOUDS")
    for item in bpy.types.Modifier.bl_rna.properties["type"].enum_items:
        kind = item.identifier
        if kind == "PARTICLE_SYSTEM":
            continue
        ob = mesh_object("Mod." + kind)
        ob.vertex_groups.new(name="Group")
        try:
            mod = ob.modifiers.new(kind, kind)
        except (TypeError, RuntimeError):
            mod = None
        if mod is None:
            bpy.data.objects.remove(ob)
            continue
        if kind == "NODES":
            mod.node_group = nodes
            getattr(mod.properties.inputs, nodes.interface.items_tree["Object"].identifier).value = target
        for prop in mod.bl_rna.properties:
            if prop.is_readonly or prop.type != "POINTER":
                continue
            fixed = {"Object": surface, "Collection": group, "Texture": texture}.get(prop.fixed_type.identifier)
            if fixed is None:
                continue
            for value in (fixed, rig, path, lattice):
                try:
                    setattr(mod, prop.identifier, value)
                except TypeError:
                    continue
                if getattr(mod, prop.identifier) is not None:
                    break
        if kind == "HOOK":
            mod.object, mod.subtarget = rig, "Bone.2"
        for name, value in (("texture_coords", "OBJECT"), ("use_object_offset", True)):
            if hasattr(mod, name):
                setattr(mod, name, value)
        if hasattr(mod, "texture_coords_object"):
            mod.texture_coords_object = target
    off = mesh_object("ModOff").modifiers.new("Boolean", "BOOLEAN")
    off.object, off.show_viewport = surface, False
    # Curves: bevels, tapers, text on a curve; metaballs; hair; grease pencil.
    bevel = link(bpy.data.objects.new("Bevel", bpy.data.curves.new("Bevel", "CURVE")))
    curve.bevel_mode, curve.bevel_object, curve.taper_object = "OBJECT", bevel, bevel
    text = bpy.data.curves.new("Text", "FONT")
    text.body, text.follow_curve = "abc", path
    link(bpy.data.objects.new("Text", text))
    for name in ("Meta", "Meta.001"):
        meta = bpy.data.metaballs.new(name)
        meta.elements.new()
        link(bpy.data.objects.new(name, meta)).parent = target
    hair = bpy.data.hair_curves.new("Hair")
    hair.surface = surface
    link(bpy.data.objects.new("Hair", hair))
    pencil = bpy.data.grease_pencils.new("Pencil")
    pencil.layers.new("Lines").parent = target
    pencil_ob = link(bpy.data.objects.new("Pencil", pencil))
    for item in bpy.types.Modifier.bl_rna.properties["type"].enum_items:
        kind = item.identifier
        if not kind.startswith("GREASE_PENCIL") and kind != "LINEART":
            continue
        try:
            mod = pencil_ob.modifiers.new(kind, kind)
        except (TypeError, RuntimeError):
            continue
        if hasattr(mod, "object"):
            for value in (surface, rig, lattice):
                try:
                    mod.object = value
                except TypeError:
                    continue
    pencil_ob.shader_effects.new("Shadow", "FX_SHADOW").object = target
    speaker = bpy.data.speakers.new("Speaker")
    link(bpy.data.objects.new("Speaker", speaker))
    for kind in ("SPHERE", "PLANE", "VOLUME"):
        link(bpy.data.objects.new("Probe." + kind, bpy.data.lightprobes.new(kind, kind)))
    # Forces, cloth, soft bodies, particles, rigid bodies.
    for ob in bpy.context.selected_objects:
        ob.select_set(False)
    wind = empty("Wind")
    bpy.context.view_layer.objects.active = wind
    wind.select_set(True)
    bpy.ops.object.forcefield_toggle()
    wind.field.type = "WIND"
    wind.select_set(False)
    emitter = mesh_object("Emitter")
    emitter.modifiers.new("Particles", "PARTICLE_SYSTEM")
    settings = emitter.particle_systems[0].settings
    settings.render_type, settings.instance_object = "OBJECT", surface
    settings.count = 10
    settings.texture_slots.add().texture = texture
    haired = mesh_object("Haired")
    haired.modifiers.new("Hair", "PARTICLE_SYSTEM")
    hair_settings = haired.particle_systems[0].settings
    hair_settings.type, hair_settings.render_type = "HAIR", "COLLECTION"
    hair_settings.instance_collection = group
    haired.particle_systems[0].use_hair_dynamics = True
    bpy.ops.rigidbody.world_add()
    for i, kind in enumerate(("ACTIVE", "PASSIVE")):
        ob = mesh_object("Rigid." + kind)
        ob.location = (0, 0, i)
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        bpy.ops.rigidbody.object_add(type=kind)
        ob.select_set(False)
    joint = empty("Joint")
    joint.select_set(True)
    bpy.context.view_layer.objects.active = joint
    bpy.ops.rigidbody.constraint_add(type="HINGE")
    joint.rigid_body_constraint.object1 = bpy.data.objects["Rigid.ACTIVE"]
    joint.rigid_body_constraint.object2 = bpy.data.objects["Rigid.PASSIVE"]
    joint.select_set(False)
    # The world, materials and textures with nodes; masks; the sequencer.
    world = bpy.data.worlds.new("World")
    scene.world = world
    if world.node_tree:
        world.node_tree.nodes.new("ShaderNodeTexCoord").object = target
    material = bpy.data.materials.new("Nodes")
    surface.data.materials.append(material)
    displacement = material.node_tree.nodes.new("ShaderNodeDisplacement")
    for node in material.node_tree.nodes:
        if node.type == "OUTPUT_MATERIAL":
            material.node_tree.links.new(node.inputs["Displacement"], displacement.outputs[0])
    driver(material.node_tree, 'nodes["Displacement"].inputs[1].default_value', None, "v",
           ("v", "SINGLE_PROP", {"id_type": "NODETREE", "id": material.node_tree,
                                 "data_path": 'nodes["Displacement"].inputs[2].default_value'}))
    image = bpy.data.images.new("Sequence", 4, 4)
    image.source = "SEQUENCE"
    img = material.node_tree.nodes.new("ShaderNodeTexImage")
    img.image = image
    img.image_user.use_auto_refresh = True
    mask = bpy.data.masks.new("Mask")
    mask.layers.new(name="Layer")
    strips = scene.sequence_editor_create().strips
    other = bpy.data.scenes.new("Other")
    other.collection.objects.link(surface)
    strips.new_scene("Scene", other, 1, 1)
    strips.new_mask("Mask", mask, 2, 1)
    strips.new_effect("Color", "COLOR", 3, 1, length=20)
    driver(scene, 'sequence_editor.strips_all["Color"].blend_alpha', None, "frame / 30")
    rig.animation_data.nla_tracks.new().strips.new("Strip", 1, target.animation_data.action)
    # Which lights shine on what.
    lamp = link(bpy.data.objects.new("Lamp", bpy.data.lights.new("Lamp", "POINT")))
    lamp.light_linking.receiver_collection = group
    lamp.light_linking.blocker_collection = group
    camera = link(bpy.data.objects.new("Camera", bpy.data.cameras.new("Camera")))
    scene.camera = camera
    scene.frame_set(1)
