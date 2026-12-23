# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""The active items of lists by their numbers, and the names of what the lists show, changed by Blender
(tools/index_steps_reference.py) and by our scripts; `log` says what is left after each step."""

import bpy

log = []
D = bpy.data
cube, rig, plane = D.objects["Cube"], D.objects["Rig"], D.objects["Cloth"]
mesh, arm = cube.data, rig.data
scene = D.scenes["Scene"]
layer = scene.view_layers[0]
tiles, slots, text = D.images["Tiles"], D.images["Slots"], D.texts["Text"]
tree = D.node_groups["Group"]
notes = (D.annotations if hasattr(D, "annotations") else D.grease_pencils)["Notes"]
hair, points = D.hair_curves["Hair"], D.pointclouds["Points"]
cloth = plane.modifiers["Cloth"]


def name(x):
    return x.name if x else None


def state():
    uv, colors = mesh.uv_layers, mesh.color_attributes
    log.append([uv.active_index, name(uv.active), [(m.name, m.active, m.active_render, m.active_clone) for m in uv]])
    log.append([mesh.uv_layer_stencil_index, mesh.uv_layer_clone_index, name(mesh.uv_layer_stencil)])
    log.append([mesh.attributes.active_index, name(mesh.attributes.active), [a.name for a in mesh.attributes]])
    log.append([colors.active_color_index, colors.render_color_index, colors.active_color_name, colors.default_color_name,
                name(colors.active_color)])
    log.append([(c.name, c.active_render) for c in mesh.vertex_colors] + [mesh.vertex_colors.active_index])
    log.append([arm.collections.active_index, arm.collections.active_name, name(arm.collections.active),
                [c.name for c in arm.collections_all]])
    log.append([layer.active_aov_index, name(layer.active_aov), layer.active_lightgroup_index, name(layer.active_lightgroup),
                [g.name for g in layer.lightgroups]])
    log.append([o.lightgroup for o in (cube, D.objects["Light"], scene.world)])
    log.append([layer.freestyle_settings.linesets.active_index, name(layer.freestyle_settings.linesets.active)])
    system = cube.particle_systems
    log.append([system.active_index, name(system.active)])
    for s in system:
        log.append([s.active_particle_target_index, s.settings.active_instanceweight_index])
        if s.settings.boids:
            log.append([s.settings.boids.active_boid_state_index, s.settings.boids.states[0].active_boid_rule_index])
    log.append([cloth.point_cache.point_caches.active_index, len(cloth.point_cache.point_caches)])
    log.append([tiles.tiles.active_index, tiles.tiles.active.number, slots.render_slots.active_index,
                name(slots.render_slots.active)])
    log.append([text.current_line_index, text.current_character, text.select_end_line_index, text.select_end_character])
    log.append([tree.interface.active_index, name(tree.interface.active)])
    log.append([notes.layers.active_index, [(n.info, n.lock) for n in notes.layers]])
    log.append([(d.attributes.active_index, [a.name for a in d.attributes]) for d in (hair, points)])
    log.append([k.name for k in mesh.shape_keys.key_blocks] + [cube.active_shape_key_index])
    log.append([c.data_path for c in mesh.shape_keys.animation_data.action.layers[0].strips[0].channelbags[0].fcurves])


def as_it_is():
    pass


def uv_maps():
    mesh.uv_layers.active_index = 1


def uv_maps_past_the_end():
    mesh.uv_layers.active_index = 40


def uv_map_by_itself():
    mesh.uv_layers["UVMap"].active = True
    mesh.uv_layers["Third"].active = False
    mesh.uv_layers["Second"].active_render = True
    mesh.uv_layers["Third"].active_clone = True


def uv_map_by_pointer():
    mesh.uv_layers.active = mesh.uv_layers["Second"]
    mesh.uv_layer_stencil_index = 2
    mesh.uv_layer_clone_index = 0


def uv_map_stencil_by_pointer():
    mesh.uv_layer_stencil = mesh.uv_layers["UVMap"]
    mesh.uv_layer_clone = mesh.uv_layers["Second"]


def uv_map_named():
    mesh.uv_layers["Second"].name = "Zwei"


def uv_map_named_as_another():
    mesh.uv_layers["Zwei"].name = "Third"


def uv_map_named_to_nothing():
    mesh.uv_layers["Third"].name = ""


def uv_map_named_as_what_has_a_meaning():
    mesh.uv_layers["Third"].name = "position"
    mesh.uv_layers["Third"].name = "material_index"


def attributes():
    mesh.attributes.active_index = 2


def attributes_none():
    mesh.attributes.active_index = -5


def attribute_by_pointer():
    mesh.attributes.active = mesh.attributes["b"]


def attribute_none_by_pointer():
    mesh.attributes.active = None


def attribute_named():
    mesh.attributes["a"].name = "weight"
    mesh.attributes["b"].name = "\u00e4" * 50


def attribute_that_is_required():
    try:
        mesh.attributes["position"].name = "x"
    except AttributeError as e:
        log.append(type(e).__name__)


def what_can_not_be_changed():
    def kind():
        cube.type = "EMPTY"

    def lists():
        mesh.vertices = mesh.edges

    for f in (kind, lists):
        try:
            f()
        except AttributeError as e:
            log.append(str(e))


def colors_():
    mesh.color_attributes.active_color_index = 1
    mesh.color_attributes.render_color_index = 2


def color_by_pointer():
    mesh.color_attributes.active_color = mesh.color_attributes["Last"]


def color_by_name():
    mesh.color_attributes.active_color_name = "Paint"
    mesh.color_attributes.default_color_name = ""


def color_named():
    mesh.color_attributes["Paint"].name = "Brush"


def vertex_colors():
    mesh.vertex_colors.active_index = 1
    mesh.vertex_colors["Col"].active_render = True


def vertex_color_by_itself():
    mesh.vertex_colors["Col"].active = True


def bone_collections():
    arm.collections.active_index = 2


def bone_collection_by_name():
    arm.collections.active_name = "One"


def bone_collection_by_a_name_none_has():
    arm.collections.active_name = "Nobody"


def bone_collection_by_pointer():
    arm.collections.active = arm.collections["Two"]


def bone_collection_named():
    arm.collections["Two"].name = "One"
    arm.collections["Three"].name = ""


def view_layers():
    layer.active_aov_index = 0
    layer.active_lightgroup_index = 1


def view_layers_past_the_end():
    layer.active_aov_index = 9
    layer.active_lightgroup_index = 9


def light_group_named():
    layer.lightgroups["Fill"].name = "a.b"


def light_group_named_as_another():
    layer.lightgroups["a_b"].name = "Rim"


def line_sets():
    layer.freestyle_settings.linesets.active_index = 0


def particles():
    cube.particle_systems.active_index = 1


def particle_targets():
    for s in cube.particle_systems:
        s.active_particle_target_index = 1
        s.settings.active_instanceweight_index = 2


def boids():
    for s in cube.particle_systems:
        if s.settings.boids:
            s.settings.boids.states[0].active_boid_rule_index = 1
            s.settings.boids.active_boid_state_index = 0


def caches():
    cloth.point_cache.point_caches.active_index = 0


def caches_last():
    cloth.point_cache.point_caches.active_index = 2


def images():
    tiles.tiles.active_index = 2
    slots.render_slots.active_index = 1


def images_past_the_end():
    tiles.tiles.active_index = 20
    slots.render_slots.active_index = 20


def lines():
    text.current_line_index = 1
    text.select_end_line_index = 2


def lines_past_the_end():
    text.current_line_index = 70


def interface():
    tree.interface.active_index = 3


def interface_panel():
    tree.interface.active_index = 2


def annotations():
    notes.layers.active_index = 0


def of_curves_and_points():
    hair.attributes.active_index = 1
    points.attributes.active_index = 0
    hair.attributes["p"].name = "radius"
    points.attributes["p"].name = "q"


def shape_keys():
    mesh.shape_keys.key_blocks["Smile"].name = "Frown"
    mesh.shape_keys.key_blocks["Blink"].name = ""


steps = [
    as_it_is, uv_maps, uv_maps_past_the_end, uv_map_by_itself, uv_map_by_pointer, uv_map_stencil_by_pointer,
    uv_map_named, uv_map_named_as_another, uv_map_named_to_nothing, uv_map_named_as_what_has_a_meaning,
    attributes, attributes_none, attribute_by_pointer, attribute_none_by_pointer, attribute_named,
    attribute_that_is_required, what_can_not_be_changed, colors_, color_by_pointer, color_by_name, color_named,
    vertex_colors, vertex_color_by_itself, bone_collections, bone_collection_by_name,
    bone_collection_by_a_name_none_has, bone_collection_by_pointer, bone_collection_named, view_layers,
    view_layers_past_the_end, light_group_named, light_group_named_as_another, line_sets, particles,
    particle_targets, boids, caches, caches_last, images, images_past_the_end, lines, lines_past_the_end,
    interface, interface_panel, annotations, of_curves_and_points, shape_keys,
]
