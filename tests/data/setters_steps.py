# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Names, the active one and the order of modifiers and constraints, with F-curves and drivers on them, changed
by Blender (tools/setters_reference.py) and by our scripts; `log` says what is left after each step."""

import bpy

log = []
ob = bpy.data.objects["Mesh"]
rig = bpy.data.objects["Rig"]
other = bpy.data.objects["Other"]
strip = bpy.data.scenes["Scene"].sequence_editor.strips_all["Color"]


def state():
    for o in (ob, other, rig):
        log.append([(m.name, m.is_active, m.use_pin_to_last) for m in o.modifiers])
        log.append([c.name for c in o.constraints])
        bag = o.animation_data.action.layers[0].strips[0].channelbags[0]
        log.append([c.data_path for c in bag.fcurves])
        for d in o.animation_data.drivers:
            log.append([d.data_path] + [t.data_path for v in d.driver.variables for t in v.targets])
    log.append([c.name for c in rig.pose.bones["Bone"].constraints])
    log.append([(m.name, m.is_active) for m in strip.modifiers])
    log.append([ob.use_extra_user, ob.users, ob.use_fake_user])


def renamed():
    ob.modifiers["A"].name = "New"


def renamed_to_a_taken_name():
    ob.modifiers["New"].name = "B"


def renamed_to_nothing():
    ob.modifiers["B"].name = ""


def renamed_with_quotes():
    ob.modifiers["C"].name = 'a "quoted" \\ name'


def renamed_long():
    ob.modifiers["D"].name = "ä" * 40
    ob.modifiers[4].name = "ä" * 40


def taken_with_a_number():
    ob.modifiers[0].name = "E.009"
    ob.modifiers[1].name = "E.009"


def constraints():
    ob.constraints["Track"].name = "Limit"
    ob.constraints["Limit"].name = ""


def bone_constraints():
    rig.pose.bones["Bone"].constraints["Copy"].name = "Moved"


def one_that_no_curve_follows():
    other.modifiers["A"].name = "Z"


def active():
    ob.modifiers[2].is_active = True
    ob.modifiers[1].is_active = False
    ob.modifiers[2].is_active = False


def pinned():
    ob.modifiers[1].use_pin_to_last = True


def pinned_another():
    ob.modifiers[0].use_pin_to_last = True


def unpinned():
    ob.modifiers[len(ob.modifiers) - 1].use_pin_to_last = False


def pinned_before_original_data():
    other.modifiers[0].use_pin_to_last = True


def strips():
    strip.modifiers["One"].name = "Two"
    strip.modifiers[1].is_active = True


def strips_to_nothing():
    strip.modifiers[0].name = ""


def extra_user():
    ob.use_extra_user = True


def fake_and_extra_user():
    ob.use_fake_user = True
    ob.use_extra_user = False


steps = [
    renamed, renamed_to_a_taken_name, renamed_to_nothing, renamed_with_quotes, renamed_long, taken_with_a_number,
    constraints, bone_constraints, one_that_no_curve_follows, active, pinned, pinned_another, unpinned,
    pinned_before_original_data, strips, strips_to_nothing, extra_user, fake_and_extra_user,
]
