# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Steps with `bpy.msgbus`, run by Blender (tools/msgbus_reference.py) and by our scripts: after each the
messages are handled, and `log` says who was told."""

import bpy

log = []
a, b, c = object(), object(), object()
cube, camera = bpy.data.objects["Cube"], bpy.data.objects["Camera"]
Object = bpy.types.Object


def told(*args):
    log.append(" ".join(str(x) for x in args))


def subscribe(key, owner, *args, **options):
    bpy.msgbus.subscribe_rna(key=key, owner=owner, args=args, notify=told, **options)


def subscribe_all():
    subscribe((Object, "location"), a, "any location")
    subscribe(cube.path_resolve("location", False), a, "cube's location")
    subscribe(cube.location, a, "cube's vector")
    subscribe(cube, a, "cube", 7)
    subscribe(Object, b, "any object")
    subscribe((Object, "hide_render"), b, "hiding", options={'PERSISTENT'})
    subscribe((Object, "hide_render"), b, "hiding", options={'PERSISTENT'})


def move_cube():
    cube.location = (1, 2, 3)


def move_twice():
    cube.location = (3, 2, 1)
    cube.location.x = 5


def move_camera():
    camera.location.x = 4


def hide():
    cube.hide_render = True


def publish_vector():
    bpy.msgbus.publish_rna(key=cube.location)


def publish_property():
    bpy.msgbus.publish_rna(key=cube.path_resolve("scale", False))


def publish_pair():
    bpy.msgbus.publish_rna(key=(Object, "location"))


def publish_type():
    bpy.msgbus.publish_rna(key=Object)


def publish_struct():
    bpy.msgbus.publish_rna(key=camera)


def clear_a():
    cube.location.y = 9
    bpy.msgbus.clear_by_owner(a)
    bpy.msgbus.clear_by_owner(c)


def clear_b():
    bpy.msgbus.clear_by_owner(b)


def follow(n):
    log.append("follow " + str(n))
    if n:
        camera.hide_render = not camera.hide_render


def raises():
    log.append("raises")
    raise RuntimeError("on purpose")


def subscribe_calls():
    bpy.msgbus.subscribe_rna(key=(Object, "scale"), owner=c, args=(1,), notify=follow)
    bpy.msgbus.subscribe_rna(key=(Object, "scale"), owner=c, args=(), notify=raises)
    bpy.msgbus.subscribe_rna(key=(Object, "scale"), owner=c, args=(0,), notify=follow)
    bpy.msgbus.subscribe_rna(key=(Object, "hide_render"), owner=c, args=("after",), notify=told)


def scale():
    cube.scale.x = 2


def errors():
    call, publish = bpy.msgbus.subscribe_rna, bpy.msgbus.publish_rna
    rest = {"owner": a, "args": (), "notify": told}
    for f in (
            lambda: call(key=(Object, "nothing"), **rest),
            lambda: call(key=(Object, 1), **rest),
            lambda: call(key=(Object, "location", 1), **rest),
            lambda: call(cube, **rest),
            lambda: call(key=cube, owner=a, args=[], notify=told),
            lambda: call(key=cube, owner=a, args=(), notify=print),
            lambda: call(key=cube, owner=a, args=()),
            lambda: call(**rest),
            lambda: publish(),
            lambda: publish(cube),
            lambda: publish(key=(Object, "nothing")),
            lambda: bpy.msgbus.clear_by_owner(12345),
    ):
        try:
            f()
            log.append("fine")
        except Exception as ex:
            log.append(type(ex).__name__ + ": " + str(ex))


steps = [
    subscribe_all, move_cube, move_twice, move_camera, hide, publish_vector, publish_property, publish_pair,
    publish_type, publish_struct, clear_a, move_cube, clear_b, move_cube, hide, subscribe_calls, scale, errors,
]
