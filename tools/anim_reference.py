# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Animation as Blender 5.3 evaluates it, as the oracle for ours.

Run inside Blender, in the background, saving into a neutral folder (see make_test_blends.py):

    blender -b --factory-startup --python-exit-code 1 --python anim_reference.py -- fcurves OUT_DIR TAG
    blender -b --factory-startup --python-exit-code 1 --python anim_reference.py -- scenes OUT_DIR TAG
    blender -b --factory-startup --python-exit-code 1 --python anim_reference.py -- keying OUT_DIR TAG
    blender -b --factory-startup --python-exit-code 1 --python anim_reference.py -- rig OUT_DIR TAG [BONES KEYS NLA FREE]

`fcurves` writes OUT_DIR/TAG_fcurves.blend and .json. Its Actions:
- "Eval": curves of every interpolation, easing, handle and modifier. The JSON has the frames and each
  curve's values there ("<path>": hexadecimal bytes of the floats), as `FCurve.evaluate` gives them.
- "Raw" and "Updated": the same curves before and after `FCurve.update()`: sorted, handles recalculated.
- "Base" and "Keyed": the same curves before and after the steps the JSON lists: keys inserted with
  every option, removed, baked, deduplicated.

`scenes` writes OUT_DIR/TAG_animation.blend and .json: objects animated by Actions with one and several
slots, NLA stacks of every blending, extrapolation and strip setting, and drivers of every type, with the
properties' evaluated values at each frame.

`keying` writes OUT_DIR/TAG_keying.blend and .json: objects before ("keyed.N.base") and after ("keyed.N") the
steps in the JSON: keys inserted through the object with every option, and deleted; into new, cyclic and
tweaked Actions, and on top of NLA strips.

`old`, in a Blender from 2.93 to 4.3, writes OUT_DIR/TAG_oldanim.blend, with Actions from before they had slots;
`old_values`, in 5.3, what it makes of it, in OUT_DIR/TAG_oldanim.json.

`rig` writes a big file for timings (not committed): an armature of BONES bones (1000) whose location,
rotation and scale have KEYS keys (100,000) in all, with NLA more tracks of the same, and prints how long Blender
takes per frame.
"""

import json
import math
import random
import struct
import sys
import time

import bpy

IPOS = [
    "CONSTANT", "LINEAR", "BEZIER", "SINE", "QUAD", "CUBIC", "QUART", "QUINT", "EXPO", "CIRC", "BACK", "BOUNCE",
    "ELASTIC",
]
EASINGS = ["AUTO", "EASE_IN", "EASE_OUT", "EASE_IN_OUT"]
HANDLES = ["FREE", "ALIGNED", "VECTOR", "AUTO", "AUTO_CLAMPED"]


def floats_hex(values):
    return struct.pack("<%df" % len(values), *values).hex()


def new_bag(name, id_type="OBJECT"):
    """An Action with a slot, a layer and a strip; the slot's channelbag."""
    action = bpy.data.actions.new(name)
    action.use_fake_user = True
    slot = action.slots.new(id_type=id_type, name="Slot")
    strip = action.layers.new("Layer").strips.new(type="KEYFRAME")
    return strip.channelbag(slot, ensure=True)


def set_keys(fc, keys):
    """`keys`: dicts with co and any other KeyframePoint property."""
    fc.keyframe_points.add(len(keys))
    for k, key in zip(fc.keyframe_points, keys):
        k.co = key["co"]
        # Types first: setting one can change the other.
        k.handle_left_type = key.get("handle_left_type", "FREE")
        k.handle_right_type = key.get("handle_right_type", "FREE")
        k.handle_left = key.get("handle_left", (key["co"][0] - 1.0, key["co"][1]))
        k.handle_right = key.get("handle_right", (key["co"][0] + 1.0, key["co"][1]))
        k.interpolation = key.get("interpolation", "BEZIER")
        for p in ("easing", "back", "amplitude", "period", "type", "select_control_point", "select_left_handle",
                  "select_right_handle"):
            if p in key:
                setattr(k, p, key[p])


def random_keys(r, n, start=1.0, whole=True, spread=(1.0, 12.0)):
    keys = []
    x = start
    for _ in range(n):
        keys.append({"co": (x, r.uniform(-5.0, 5.0))})
        d = r.uniform(*spread)
        x += max(1, round(d)) if whole else d
    return keys


def add_modifier(fc, kind, **props):
    m = fc.modifiers.new(type=kind)
    for k, v in props.items():
        setattr(m, k, v)
    return m


def eval_curves(bag):
    r = random.Random(1)
    # Every interpolation with every easing.
    for ipo in IPOS:
        for easing in EASINGS:
            fc = bag.fcurves.new("ipo.%s.%s" % (ipo, easing))
            fc.extrapolation = r.choice(["CONSTANT", "LINEAR"])
            keys = random_keys(r, 6, whole=r.random() < 0.5)
            for k in keys:
                k.update(interpolation=ipo, easing=easing, back=r.choice([0.0, 1.70158, r.uniform(0.0, 5.0)]),
                         amplitude=r.choice([0.0, 0.8, r.uniform(0.0, 9.0)]),
                         period=r.choice([0.0, 4.1, r.uniform(0.5, 9.0)]),
                         handle_left_type="AUTO_CLAMPED", handle_right_type="AUTO_CLAMPED")
            # The same height twice, and on the next frame.
            keys[3]["co"] = (keys[3]["co"][0], keys[2]["co"][1])
            set_keys(fc, keys)
            fc.update()
    # Free handles: over each other, past the next key, straight up, of no length.
    for i in range(24):
        fc = bag.fcurves.new("bezier.%02d" % i)
        fc.extrapolation = ["CONSTANT", "LINEAR"][i % 2]
        keys = random_keys(r, 6, whole=i % 3 != 0)
        for k in keys:
            x, y = k["co"]
            reach = r.choice([0.0, 0.5, 5.0, 25.0])
            k["handle_left"] = (x - reach * r.random(), y + r.uniform(-9.0, 9.0))
            k["handle_right"] = (x + reach * r.random(), y + r.uniform(-9.0, 9.0))
        set_keys(fc, keys)
    # Few keys, and keys nearly or exactly on one frame.
    for name, keys in {
        "one": [(5.0, 2.0)],
        "two": [(5.0, 2.0), (9.0, -1.0)],
        "flat": [(5.0, 2.0), (9.0, 2.0), (12.0, 2.0)],
        "close": [(5.0, 2.0), (5.00001, 3.0), (5.0005, 4.0), (9.0, 1.0), (9.0, 7.0), (12.0, 0.0)],
        "big": [(-100000.0, 1e6), (1.0, -1e6), (100000.0, 1e7)],
    }.items():
        for ipo in ("LINEAR", "BEZIER", "BOUNCE"):
            fc = bag.fcurves.new("few.%s.%s" % (name, ipo))
            fc.extrapolation = "LINEAR"
            set_keys(fc, [{"co": k, "interpolation": ipo} for k in keys])

    def curve(name, keys=None, **key_props):
        fc = bag.fcurves.new("mod." + name)
        if keys is None:
            keys = random_keys(r, 5, whole=r.random() < 0.7)
        for k in keys:
            k.update(handle_left_type="AUTO", handle_right_type="AUTO")
            k.update(key_props)
        set_keys(fc, keys)
        fc.update()
        return fc

    for mode, order, additive in [(m, o, a) for m in ("POLYNOMIAL", "POLYNOMIAL_FACTORISED") for o in (1, 2, 4)
                                  for a in (False, True)]:
        fc = curve("generator.%s.%d.%d" % (mode, order, additive))
        m = add_modifier(fc, "GENERATOR", mode=mode, poly_order=order, use_additive=additive)
        for i in range(len(m.coefficients)):
            m.coefficients[i] = r.uniform(-1.0, 1.0)
    for function in ("SIN", "COS", "TAN", "SQRT", "LN", "SINC"):
        for additive in (False, True):
            fc = curve("function.%s.%d" % (function, additive))
            add_modifier(fc, "FNGENERATOR", function_type=function, use_additive=additive, amplitude=r.uniform(0.5, 3.0),
                         phase_multiplier=r.uniform(0.1, 1.0), phase_offset=r.uniform(-1.0, 1.0),
                         value_offset=r.uniform(-1.0, 1.0))
    for i in range(4):
        fc = curve("envelope.%d" % i)
        m = add_modifier(fc, "ENVELOPE", reference_value=r.uniform(-1.0, 1.0), default_min=-2.0, default_max=1.5)
        for f in sorted(r.sample(range(-10, 60), 1 + i * 2)):
            p = m.control_points.add(f)
            p.min = r.uniform(-3.0, 0.0)
            p.max = r.uniform(0.0, 3.0)
    modes = ["NONE", "REPEAT", "REPEAT_OFFSET", "MIRROR"]
    for i, (before, after) in enumerate((b, a) for b in modes for a in modes):
        fc = curve("cycles.%s.%s" % (before, after))
        add_modifier(fc, "CYCLES", mode_before=before, mode_after=after, cycles_before=[0, 2][i % 2],
                     cycles_after=[0, 1, 3][i % 3])
    for i in range(16):
        fc = curve("noise.%02d" % i)
        add_modifier(fc, "NOISE", blend_type=["REPLACE", "ADD", "SUBTRACT", "MULTIPLY"][i % 4],
                     scale=r.choice([0.0, 1.0, r.uniform(0.5, 20.0)]), strength=r.uniform(0.1, 3.0),
                     phase=r.uniform(-5.0, 5.0), offset=r.uniform(-9.0, 9.0), depth=i % 5,
                     lacunarity=r.uniform(1.0, 3.0), roughness=r.uniform(0.1, 0.9), use_legacy_noise=i >= 8)
    for i in range(6):
        fc = curve("limits.%d" % i)
        add_modifier(fc, "LIMITS", use_min_x=i % 2 == 0, min_x=4.0, use_max_x=i % 3 == 0, max_x=15.0,
                     use_min_y=i > 2, min_y=-1.0, use_max_y=i % 2 == 1, max_y=1.25)
    for i in range(6):
        fc = curve("stepped.%d" % i)
        add_modifier(fc, "STEPPED", frame_step=[2.0, 3.5, 5.0][i % 3], frame_offset=[0.0, 1.5][i % 2],
                     use_frame_start=i > 2, frame_start=6.0, use_frame_end=i > 3, frame_end=20.0)
    for i in range(6):
        fc = curve("smooth.%d" % i)
        add_modifier(fc, "SMOOTH", sigma=[0.33, 0.1, 2.0][i % 3], filter_width=[6, 1, 20][i // 2])
    # Influence, and the range it works in.
    for i in range(12):
        fc = curve("range.%02d" % i)
        kind = ["GENERATOR", "FNGENERATOR", "NOISE", "CYCLES", "STEPPED", "LIMITS"][i % 6]
        m = add_modifier(fc, kind)
        if kind == "LIMITS":
            m.use_max_y, m.max_y = True, 0.5
        m.use_influence, m.influence = i % 4 != 0, r.random()
        if i % 3:
            m.use_restricted_range = True
            m.frame_start, m.frame_end = 5.0, 30.0
            m.blend_in, m.blend_out = r.choice([0.0, 4.0]), r.choice([0.0, 6.5])
        m.mute = i == 11
    # Several at once; cycles only work as the first.
    for i, kinds in enumerate([
        ("CYCLES", "NOISE"), ("CYCLES", "STEPPED", "LIMITS"), ("NOISE", "CYCLES"), ("STEPPED", "STEPPED"),
        ("LIMITS", "FNGENERATOR", "NOISE", "ENVELOPE"), ("SMOOTH", "GENERATOR"), ("GENERATOR", "SMOOTH"),
        ("CYCLES", "CYCLES"),
    ]):
        fc = curve("stack.%d" % i)
        for j, kind in enumerate(kinds):
            m = add_modifier(fc, kind)
            if kind == "STEPPED":
                m.frame_step = 3.0 + j
            if kind == "CYCLES":
                m.mode_after = "REPEAT_OFFSET"
            if kind in ("GENERATOR", "FNGENERATOR"):
                m.use_additive = True
    # Modifiers without any keys.
    for kind in ("GENERATOR", "FNGENERATOR", "NOISE", "CYCLES", "STEPPED"):
        add_modifier(bag.fcurves.new("empty." + kind), kind)
    # Samples.
    for i in range(3):
        fc = curve("samples.%d" % i)
        fc.convert_to_samples(2 + i, 30)
        if i == 1:
            add_modifier(fc, "CYCLES", mode_after="REPEAT_OFFSET")
    for start, end in ((0, 12), (5, 20), (9, 14), (14, 16)):
        fc = curve("unsampled.%d" % start)
        fc.convert_to_samples(4, 12)
        fc.convert_to_keyframes(start, end)


def handle_curves(bags):
    """The same curves in every bag, in states `update()` has work with."""
    for i in range(96):
        for bag in bags:
            r = random.Random(1000 + i)
            fc = bag.fcurves.new("handles.%02d" % i)
            fc.auto_smoothing = ["NONE", "CONT_ACCEL"][i % 2]
            fc.extrapolation = ["CONSTANT", "LINEAR"][(i // 2) % 2]
            n = [2, 3, 4, 7, 12, 5, 30][i % 7]
            keys = random_keys(r, n, whole=r.random() < 0.5, spread=(0.2, 12.0))
            style = i // 16
            for k in keys:
                if style == 0:
                    h = (HANDLES[3 + (i // 4) % 2],) * 2
                elif style < 4:
                    h = (r.choice(HANDLES), r.choice(HANDLES))
                else:
                    h = (r.choice(["AUTO", "AUTO_CLAMPED", "AUTO_CLAMPED", "VECTOR"]),) * 2
                x, y = k["co"]
                k.update(handle_left_type=h[0], handle_right_type=h[1],
                         handle_left=(x - r.uniform(0.0, 6.0), y + r.uniform(-4.0, 4.0)),
                         handle_right=(x + r.uniform(0.0, 6.0), y + r.uniform(-4.0, 4.0)),
                         select_left_handle=r.random() < 0.5, select_control_point=r.random() < 0.5)
            if i % 5 == 1 and n > 3:
                # A plateau, and a run that goes one way.
                keys[2]["co"] = (keys[2]["co"][0], keys[1]["co"][1])
            if i % 8 == 5:
                # Out of order, and two on one frame.
                r.shuffle(keys)
                keys[0]["co"] = (keys[1]["co"][0], keys[0]["co"][1])
            if i % 4 == 3:
                # Before the keys are there, as it recalculates the handles too.
                m = add_modifier(fc, "CYCLES")
                if i % 8 == 7:
                    m.mode_before = m.mode_after = "REPEAT_OFFSET"
                if i % 3 == 0:
                    keys[-1]["co"] = (keys[-1]["co"][0], keys[0]["co"][1])
            set_keys(fc, keys)


def keying(base, keyed):
    """Curves before and after a list of steps; the steps."""
    steps = {}
    option_sets = [set(), {"REPLACE"}, {"NEEDED"}, {"FAST"}, {"REPLACE", "FAST"}, {"NEEDED", "FAST"}]
    for i in range(72):
        r = random.Random(5000 + i)
        seed = r.random()
        name = "keying.%02d" % i
        curves = []
        for bag in (base, keyed):
            r = random.Random(seed)
            fc = bag.fcurves.new(name)
            fc.auto_smoothing = ["NONE", "CONT_ACCEL"][i % 2]
            if i % 3 == 2:
                m = add_modifier(fc, "CYCLES")
                if i % 6 == 5:
                    m.mode_after = "REPEAT_OFFSET"
            n = [0, 1, 2, 5, 9][i % 5]
            keys = random_keys(r, n, whole=True, spread=(2.0, 12.0))
            for k in keys:
                h = HANDLES[3:] if i % 4 < 2 else HANDLES
                k.update(handle_left_type=r.choice(h), handle_right_type=r.choice(h),
                         interpolation="BEZIER" if i % 3 else r.choice(IPOS))
            set_keys(fc, keys)
            if n:
                fc.update()
            curves.append(fc)
        fc = curves[1]
        log = []
        for _ in range(8):
            kind = r.choice(["insert"] * 8 + ["remove", "bake", "dedup", "handles", "sort"])
            if kind == "insert":
                frame = float(r.randrange(-10, 70)) if r.random() < 0.7 else r.uniform(-10.0, 70.0)
                value = r.uniform(-5.0, 5.0)
                if r.random() < 0.2:
                    value = fc.evaluate(frame)
                options = r.choice(option_sets)
                ktype = r.choice(["KEYFRAME", "BREAKDOWN", "MOVING_HOLD", "EXTREME", "JITTER", "GENERATED"])
                fc.keyframe_points.insert(frame, value, options=options, keyframe_type=ktype)
                log.append(["insert", frame, value, sorted(options), ktype])
            elif kind == "remove" and len(fc.keyframe_points) > 1:
                at = r.randrange(len(fc.keyframe_points))
                fast = r.random() < 0.5
                fc.keyframe_points.remove(fc.keyframe_points[at], fast=fast)
                log.append(["remove", at, fast])
            elif kind == "bake" and i % 6 == 1:
                start = r.randrange(0, 20)
                remove = r.choice(["NONE", "IN_RANGE", "OUT_RANGE", "ALL"])
                step = r.choice([1.0, 2.0, 2.5])
                fc.bake(start, start + 12, step=step, remove=remove)
                log.append(["bake", start, start + 12, step, remove])
            elif kind == "dedup" and len(fc.keyframe_points):
                fc.keyframe_points.deduplicate()
                log.append(["dedup"])
            elif kind == "handles" and len(fc.keyframe_points):
                fc.keyframe_points.handles_recalc()
                log.append(["handles"])
            elif kind == "sort" and len(fc.keyframe_points):
                fc.keyframe_points.sort()
                log.append(["sort"])
        steps[name] = log
    return steps


def fcurves(out, tag):
    ev = new_bag("Eval")
    eval_curves(ev)
    handle_curves([new_bag("Raw"), new_bag("Updated")])
    updated = bpy.data.actions["Updated"].layers[0].strips[0].channelbags[0]
    for fc in updated.fcurves:
        fc.update()
    steps = keying(new_bag("Base"), new_bag("Keyed"))

    frames = [f * 0.75 for f in range(-20, 80)]
    frames += [f + d for f in range(1, 40, 4) for d in (0.0001, 0.333, -0.001)] + [-1234.5, 999.25]
    bags = {a.name: a.layers[0].strips[0].channelbags[0] for a in bpy.data.actions}
    values = {}
    for name in ("Eval", "Updated"):
        values[name] = {fc.data_path: floats_hex([fc.evaluate(f) for f in frames]) for fc in bags[name].fcurves}
    bpy.ops.wm.save_as_mainfile(filepath="%s/%s_fcurves.blend" % (out, tag), compress=True)
    with open("%s/%s_fcurves.json" % (out, tag), "w", newline="\n") as f:
        json.dump({"frames": frames, "values": values, "steps": steps}, f, separators=(",", ":"))
        f.write("\n")
    print("fcurves:", {k: len(v) for k, v in values.items()}, "x", len(frames), "frames")


def new_object(name):
    ob = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def animate(r, action, ob, paths, frames=(1.0, 41.0), quaternion=False):
    """Keys on an Action's slot for an object; the slot."""
    slot = action.slots.new(id_type="OBJECT", name=ob.name)
    if not action.layers:
        action.layers.new("Layer").strips.new(type="KEYFRAME")
    bag = action.layers[0].strips[0].channelbag(slot, ensure=True)
    for path, length, low, high in paths:
        for i in range(length):
            if r.random() < 0.2 and length == 3:
                continue
            fc = bag.fcurves.new(path, index=i)
            fc.extrapolation = r.choice(["CONSTANT", "LINEAR"])
            n = r.randrange(2, 5)
            for k in range(n):
                f = frames[0] + (frames[1] - frames[0]) * k / (n - 1)
                fc.keyframe_points.insert(f, r.uniform(low, high)).interpolation = r.choice(IPOS[1:5])
    return slot


TRANSFORMS = [("location", 3, -5.0, 5.0), ("rotation_euler", 3, -3.0, 3.0), ("scale", 3, 0.2, 3.0)]


class Watch:
    """The properties to compare, and their values on each frame."""

    def __init__(self):
        self.paths = {}
        self.values = {}

    def add(self, ob, *paths):
        for p in paths:
            self.paths.setdefault(ob.name, []).append(p)
            self.values["%s|%s" % (ob.name, p)] = []

    def read(self, depsgraph):
        for name, paths in self.paths.items():
            ob = bpy.data.objects[name].evaluated_get(depsgraph)
            for p in paths:
                v = ob.data.shape_keys.path_resolve(p) if p.startswith("key_blocks") else ob.path_resolve(p)
                v = [float(v)] if isinstance(v, (int, float, bool)) else [float(x) for x in v]
                self.values["%s|%s" % (name, p)] += v


def action_scenes(watch):
    r = random.Random(11)
    # Two objects on two slots of one Action, one without a slot.
    shared = bpy.data.actions.new("Shared")
    for i in range(3):
        ob = new_object("shared.%d" % i)
        ob.location = (i, 2.0, 3.0)
        slot = animate(r, shared, ob, TRANSFORMS)
        ob.animation_data_create().action = shared
        ob.animation_data.action_slot = slot if i < 2 else None
        watch.add(ob, "location", "rotation_euler", "scale")
    # Custom properties of every kind, with limits.
    ob = new_object("custom")
    values = {"float": 1.0, "int": 3, "bool": True, "array": [1.0, 2.0, 3.0, 4.0, 5.0], "ints": [1, 2, 3],
              'say "hi"\\': 0.5, "limited": 0.5, "limited int": 2}
    for k, v in values.items():
        ob[k] = v
    ob.id_properties_ui("limited").update(min=-1.0, max=1.0)
    ob.id_properties_ui("limited int").update(min=0, max=2)
    action = bpy.data.actions.new("Custom")
    paths = [('["%s"]' % k.replace("\\", "\\\\").replace('"', '\\"'), len(v) if isinstance(v, list) else 1, -4.0, 4.0)
             for k, v in values.items()]
    slot = animate(r, action, ob, paths + [("hide_render", 1, -0.5, 1.5), ("color", 4, -0.5, 2.0),
                                          ("pass_index", 1, -5.0, 9.0), ("no.such.path", 1, 0.0, 1.0)])
    ob.animation_data_create().action = action
    ob.animation_data.action_slot = slot
    watch.add(ob, *[p[0] for p in paths], "hide_render", "color", "pass_index")
    # Muted curves and groups, and modifiers.
    ob = new_object("muted")
    action = bpy.data.actions.new("Muted")
    slot = animate(r, action, ob, TRANSFORMS)
    ob.animation_data_create().action = action
    ob.animation_data.action_slot = slot
    bag = action.layers[0].strips[0].channelbags[0]
    group = bag.groups.new("Group")
    for i, fc in enumerate(bag.fcurves):
        if i % 3 == 0:
            fc.mute = True
        if fc.data_path == "scale":
            fc.group = group
        if i % 2:
            add_modifier(fc, "CYCLES", mode_after="MIRROR")
    group.mute = True
    watch.add(ob, "location", "rotation_euler", "scale")
    # Shape keys, whose values have limits.
    me = bpy.data.meshes.new("Keyed")
    me.from_pydata([(0, 0, 0), (1, 0, 0), (0, 1, 0)], [], [(0, 1, 2)])
    ob = bpy.data.objects.new("shapes", me)
    bpy.context.scene.collection.objects.link(ob)
    for name in ("Basis", "One", "Two"):
        ob.shape_key_add(name=name)
    me.shape_keys.key_blocks["Two"].slider_min = -2.0
    for name in ("One", "Two"):
        kb = me.shape_keys.key_blocks[name]
        for f, v in ((1, 0.0), (15, 1.0), (30, -0.5), (50, 0.75)):
            kb.value = v
            kb.keyframe_insert("value", frame=f)
        for fc in me.shape_keys.animation_data.action.layers[0].strips[0].channelbags[0].fcurves:
            for k in fc.keyframe_points:
                k.co.y *= 1.5
        watch.add(ob, 'key_blocks["%s"].value' % name)


def nla_scenes(watch):
    window = bpy.context.window_manager.windows[0]
    area = window.screen.areas[0]
    area.type = "NLA_EDITOR"
    region = next(r for r in area.regions if r.type == "WINDOW")

    def operate(ob, strips, op, **kwargs):
        """A NLA operator on some strips."""
        with bpy.context.temp_override(window=window, area=area, region=region):
            layer = window.view_layer
            layer.update()
            for other in layer.objects:
                if other is not None:
                    other.select_set(other == ob)
            layer.objects.active = ob
            # New strips are selected, and the operators take those of every object.
            for other in bpy.data.objects:
                if other != ob and other.animation_data:
                    for t in other.animation_data.nla_tracks:
                        for s in t.strips:
                            s.select = False
            for t in ob.animation_data.nla_tracks:
                t.select = False
                for s in t.strips:
                    s.select = s in strips
            getattr(bpy.ops.nla, op)(**kwargs)

    for i in range(60):
        r = random.Random(300 + i)
        ob = new_object("nla.%02d" % i)
        ob.rotation_mode = ["XYZ", "QUATERNION", "AXIS_ANGLE"][i % 3]
        ob.location = [r.uniform(-2.0, 2.0) for _ in range(3)]
        rotation = ["rotation_euler", "rotation_quaternion", "rotation_axis_angle"][i % 3]
        ob["custom"] = 2.0
        ob.id_properties_ui("custom").update(default=0.75)
        ob["times"] = 5
        paths = [("location", 3, -5.0, 5.0), (rotation, 3 if i % 3 == 0 else 4, -1.0, 1.0), ("scale", 3, 0.2, 3.0),
                 ('["custom"]', 1, -2.0, 2.0), ('["times"]', 1, 0.0, 20.0)]
        ad = ob.animation_data_create()
        actions = []
        for a in range(3):
            action = bpy.data.actions.new("NLA.%02d.%d" % (i, a))
            use = [p for p in paths if r.random() < 0.8] or paths
            animate(r, action, ob, use, frames=(1.0, float(r.choice([11, 16, 21]))))
            actions.append(action)
        blends = ["REPLACE", "COMBINE", "ADD", "SUBTRACT", "MULTIPLY"]
        for t in range(1 + i % 4):
            track = ad.nla_tracks.new()
            track.name = "Track %d" % t
            start = r.choice([1, 5, 12])
            strips = []
            for s in range(r.choice([1, 2, 3])):
                strip = track.strips.new("Strip", start, r.choice(actions))
                strip.blend_type = r.choice(blends)
                strip.extrapolation = r.choice(["NOTHING", "HOLD", "HOLD_FORWARD"])
                strip.repeat = r.choice([1.0, 1.0, 2.0, 1.5])
                strip.scale = r.choice([1.0, 1.0, 0.5, 1.7])
                strip.use_reverse = r.random() < 0.25
                strip.mute = r.random() < 0.08
                if r.random() < 0.5:
                    length = strip.frame_end - strip.frame_start
                    strip.blend_in = r.uniform(0.0, length / 2)
                    strip.blend_out = r.uniform(0.0, length / 2)
                elif r.random() < 0.3:
                    strip.use_auto_blend = True
                if r.random() < 0.25:
                    strip.use_animated_influence = True
                    fc = strip.fcurves.find("influence")
                    for k in range(3):
                        fc.keyframe_points.insert(strip.frame_start + k * 6, r.uniform(-0.2, 1.2))
                if r.random() < 0.15:
                    strip.use_animated_time = True
                    strip.use_animated_time_cyclic = r.random() < 0.5
                    fc = strip.fcurves.find("strip_time")
                    for k in range(3):
                        fc.keyframe_points.insert(strip.frame_start + k * 6, r.uniform(0.0, 30.0))
                strips.append(strip)
                start = int(strip.frame_end) + r.choice([1, 3, 8])
            if i % 5 == 1 and len(strips) > 1:
                operate(ob, strips[:2], "transition_add")
                for s in track.strips:
                    if s.type == "TRANSITION":
                        s.use_reverse = r.random() < 0.3
            if i % 5 == 2:
                operate(ob, strips[:2], "fmodifier_add", type=r.choice(["STEPPED", "NOISE", "FNGENERATOR"]),
                        only_active=False)
            if i % 5 in (3, 4) and t == 0:
                if i % 5 == 4 and len(strips) > 1:
                    operate(ob, strips[:2], "transition_add")
                for _ in range(2 if i % 10 == 3 else 1):
                    operate(ob, list(track.strips)[:3], "meta_add")
                for s in track.strips:
                    if s.type == "META":
                        s.blend_type = r.choice(blends)
                        s.extrapolation = r.choice(["HOLD", "NOTHING"])
            track.mute = r.random() < 0.1
        if i % 4:
            ad.action = actions[0]
            ad.action_blend_type = r.choice(blends)
            ad.action_extrapolation = r.choice(["NOTHING", "HOLD", "HOLD_FORWARD"])
            ad.action_influence = r.choice([1.0, 0.0, r.random()])
        if i % 12 == 7:
            ad.nla_tracks[0].is_solo = True
        if i % 12 == 9:
            ad.use_nla = False
        if i % 6 == 5:
            clips = [(t, s) for t in ad.nla_tracks for s in t.strips if s.type == "CLIP"]
            if clips:
                track, strip = r.choice(clips)
                for t in ad.nla_tracks:
                    t.select = t == track
                    for s in t.strips:
                        s.select = s == strip
                ad.nla_tracks.active = track
                ad.use_tweak_mode = True
        watch.add(ob, "location", rotation, "scale", '["custom"]', '["times"]')


EXPRESSIONS = [
    "var", "var * 2 + 1", "-var", "sin(var) + cos(var_001)", "min(var, var_001, 1)", "max(var, 2) - 1",
    "var if var > 0 else var_001", "0 < var < 2", "var and var_001", "var or 3", "not var", "abs(var) ** 1",
    "frame / 10", "frame * var", "1 / (frame - 10)", "sqrt(var)", "log(var)", "pow(abs(var), 0.5)", "fmod(var, 1)",
    "clamp(var)", "clamp(var, -1, 2)", "lerp(1, 5, var)", "smoothstep(0, 10, frame)", "radians(var)", "degrees(var)",
    "atan2(var, var_001)", "floor(var) + ceil(var)", "round(var)", "trunc(var * 10) / 10", "int(var)", "exp(var)",
    "1 if var >= var_001 else 2 if var == 0 else 3", "var != var_001", "pi", "True + False", "2.5e-1 * var",
    "(var + (var_001 - 1)) * -2", "asin(var / 5)", "acos(0.3)", "tan(var)", "var // 2", "[1, 2, 3][1]",
]


def driver_scenes(watch):
    r = random.Random(77)
    targets = []
    for i in range(4):
        ob = new_object("target.%d" % i)
        ob.rotation_mode = ["XYZ", "ZYX", "QUATERNION", "AXIS_ANGLE"][i]
        ob.delta_location = (0.5, 0.0, -0.25)
        ob["prop"] = 1.5
        ob["props"] = [1.0, 2.0, 3.0]
        rotation = ["rotation_euler", "rotation_euler", "rotation_quaternion", "rotation_axis_angle"][i]
        action = bpy.data.actions.new("Target.%d" % i)
        slot = animate(r, action, ob, [("location", 3, -3.0, 3.0), (rotation, 3 if i < 2 else 4, -1.5, 1.5),
                                      ("scale", 3, 0.5, 2.0), ('["prop"]', 1, -3.0, 3.0), ('["props"]', 3, -3.0, 3.0)])
        ob.animation_data_create().action = action
        ob.animation_data.action_slot = slot
        if i in (1, 3):
            ob.parent = targets[i - 1]
        targets.append(ob)
    bpy.context.view_layer.update()
    targets[1].matrix_parent_inverse = targets[0].matrix_world.inverted()

    count = [0]

    def driven(setup):
        ob = new_object("driven.%03d" % count[0])
        count[0] += 1
        ob["value"] = -123.0
        fc = ob.driver_add('["value"]')
        # `driver_add` gives it a modifier; only some keep it.
        while fc.modifiers:
            fc.modifiers.remove(fc.modifiers[0])
        setup(fc, fc.driver)
        watch.add(ob, '["value"]')

    def prop(driver, target, path, name=None):
        v = driver.variables.new()
        v.type = "SINGLE_PROP"
        v.targets[0].id = target
        v.targets[0].data_path = path
        if name:
            v.name = name
        return v

    paths = ["location[0]", "location.x", "rotation_euler[2]", "scale[1]", '["prop"]', '["props"][1]', "delta_location[0]",
             "hide_render", "pass_index", '["nothing"]', "location[7]", "location"]

    def single(path, fallback=None):
        def setup(fc, d):
            d.type = "AVERAGE"
            v = prop(d, targets[0], path)
            if fallback is not None:
                v.targets[0].use_fallback_value = True
                v.targets[0].fallback_value = fallback
        return setup

    for p in paths:
        driven(single(p))
        driven(single(p, 4.5))
    for kind in ("AVERAGE", "SUM", "MIN", "MAX"):
        for n in (0, 2, 4):
            def setup(fc, d):
                d.type = kind
                for k in range(n):
                    prop(d, targets[k], "location[%d]" % (k % 3))
            driven(setup)
    for e in EXPRESSIONS:
        def setup(fc, d):
            d.type = "SCRIPTED"
            prop(d, targets[0], '["prop"]')
            prop(d, targets[1], "location[1]")
            d.expression = e
        driven(setup)
    types = [e.identifier for e in bpy.types.DriverTarget.bl_rna.properties["transform_type"].enum_items]
    spaces = ["WORLD_SPACE", "TRANSFORM_SPACE", "LOCAL_SPACE"]
    modes = [e.identifier for e in bpy.types.DriverTarget.bl_rna.properties["rotation_mode"].enum_items]
    for i, (t, space) in enumerate((t, s) for t in types for s in spaces):
        for mode in (modes if t.startswith("ROT") and space == spaces[i % 3] else ["AUTO"]):
            def setup(fc, d):
                d.type = "SUM"
                v = d.variables.new()
                v.type = "TRANSFORMS"
                v.targets[0].id = targets[(i + len(mode)) % 4]
                v.targets[0].transform_type = t
                v.targets[0].transform_space = space
                v.targets[0].rotation_mode = mode
            driven(setup)
    for i in range(8):
        def setup(fc, d):
            d.type = "SUM"
            v = d.variables.new()
            v.type = ["ROTATION_DIFF", "LOC_DIFF"][i % 2]
            v.targets[0].id = targets[i % 4]
            v.targets[1].id = targets[(i + 1 + i // 4) % 4] if i != 7 else None
            if i % 2:
                v.targets[0].transform_space = spaces[i // 2 % 3]
                v.targets[1].transform_space = spaces[i // 4 % 3]
        driven(setup)
    # The driver's curve: keys, modifiers, limits of modifiers.
    for i in range(6):
        def setup(fc, d):
            d.type = "SUM"
            prop(d, targets[0], '["prop"]')
            if i < 3:
                for x, y in ((-3.0, 5.0), (0.0, 1.0), (2.5, -4.0)):
                    fc.keyframe_points.insert(x, y)
                fc.extrapolation = ["CONSTANT", "LINEAR"][i % 2]
            if i > 1:
                m = add_modifier(fc, "GENERATOR")
                m.coefficients = (0.5, -2.0)
                if i > 3:
                    m.use_restricted_range = True
                    m.frame_start, m.frame_end = -1.0, 1.0
                m.use_additive = i == 5
        driven(setup)


def keying_scenes(watch):
    """Keys inserted through objects, with every option, also below and on top of the NLA. Each object
    "keyed.N" has a twin "keyed.N.base" in the state it was in before the steps."""
    steps = {}
    options = [set(), {"INSERTKEY_NEEDED"}, {"INSERTKEY_REPLACE"}, {"INSERTKEY_AVAILABLE"}, {"INSERTKEY_CYCLE_AWARE"},
               {"INSERTKEY_NEEDED", "INSERTKEY_CYCLE_AWARE"}]
    for i in range(48):
        name = "keyed.%02d" % i
        seed = 900 + i
        for twin in (name + ".base", name):
            r = random.Random(seed)
            ob = new_object(twin)
            ob.rotation_mode = ["XYZ", "QUATERNION"][i % 2]
            rotation = ["rotation_euler", "rotation_quaternion"][i % 2]
            ob["custom"] = 1.0
            ob["times"] = 4
            paths = [("location", 3, -5.0, 5.0), (rotation, 3 + i % 2, -1.0, 1.0), ("scale", 3, 0.2, 3.0),
                     ('["custom"]', 1, -2.0, 2.0), ('["times"]', 1, 0.0, 9.0)]
            ad = None
            if i % 4:
                ad = ob.animation_data_create()
                action = bpy.data.actions.new(twin)
                slot = animate(r, action, ob, [p for p in paths if r.random() < 0.6], frames=(1.0, 21.0))
                if i % 4 == 2:
                    action.use_frame_range = True
                    action.use_cyclic = True
                    action.frame_start, action.frame_end = 1.0, 21.0
                    for fc in action.layers[0].strips[0].channelbags[0].fcurves:
                        if r.random() < 0.5:
                            add_modifier(fc, "CYCLES", mode_after=r.choice(["REPEAT", "REPEAT_OFFSET"]))
                if i % 4 == 3:
                    blends = ["REPLACE", "COMBINE", "ADD", "SUBTRACT", "MULTIPLY"]
                    for t in range(2):
                        other = bpy.data.actions.new(twin + ".nla%d" % t)
                        animate(r, other, ob, paths, frames=(1.0, 21.0))
                        strip = ad.nla_tracks.new().strips.new("Strip", 1, other)
                        strip.blend_type = r.choice(blends)
                        strip.use_animated_influence = True
                        strip.influence = r.choice([1.0, 0.5])
                        strip.fcurves.find("influence").keyframe_points[0].co.y = strip.influence
                    ad.action_blend_type = r.choice(blends)
                    ad.action_influence = r.choice([1.0, 0.6, 0.25])
                ad.action = action
                ad.action_slot = slot
                if i % 8 == 7:
                    ad.action = None
                    track = ad.nla_tracks[0]
                    ad.nla_tracks.active = track
                    for t in ad.nla_tracks:
                        t.select = t == track
                        for s in t.strips:
                            s.select = t == track
                    ad.use_tweak_mode = True
        log = []
        ob = bpy.data.objects[name]
        r = random.Random(seed * 7)
        for _ in range(8):
            path, length, low, high = r.choice(paths)
            frame = r.choice([1.0, 11.0, 21.0, float(r.randrange(-10, 50)), r.uniform(1.0, 30.0)])
            value = [r.uniform(low, high) for _ in range(length)]
            if path == '["times"]':
                value = [round(value[0])]
            index = -1 if length == 1 or r.random() < 0.6 else r.randrange(length)
            if path.startswith("["):
                ob[path[2:-2]] = value[0]
            else:
                setattr(ob, path, value)
            opts = r.choice(options)
            keytype = r.choice(["KEYFRAME", "BREAKDOWN"])
            ok = False
            error = ""
            try:
                ok = ob.keyframe_insert(path, index=index, frame=frame, options=opts, keytype=keytype)
            except (RuntimeError, TypeError) as e:
                error = str(e)[:60]
            log.append([path, index, frame, value, sorted(opts), bool(ok), error, keytype])
            if r.random() < 0.15:
                try:
                    ok = ob.keyframe_delete(path, index=index, frame=frame)
                except (RuntimeError, TypeError):
                    ok = False
                log.append(["delete", path, index, frame, bool(ok)])
        steps[name] = log
    return steps


def scenes(out, tag):
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    watch = Watch()
    action_scenes(watch)
    nla_scenes(watch)
    driver_scenes(watch)
    scene = bpy.context.scene
    frames = [-5.0, 0.0] + [1.0 + 1.5 * i for i in range(30)] + [60.0, 100.25]
    for f in frames:
        scene.frame_set(math.floor(f), subframe=f - math.floor(f))
        watch.read(bpy.context.evaluated_depsgraph_get())
    scene.frame_set(1)
    simple = {ob.name: ob.animation_data.drivers[0].driver.is_simple_expression
              for ob in bpy.data.objects if ob.name.startswith("driven.")
              and ob.animation_data.drivers[0].driver.type == "SCRIPTED"}
    bpy.ops.wm.save_as_mainfile(filepath="%s/%s_animation.blend" % (out, tag), compress=True)
    with open("%s/%s_animation.json" % (out, tag), "w", newline="\n") as f:
        json.dump({"frames": frames, "values": {k: floats_hex(v) for k, v in watch.values.items()},
                   "simple": simple}, f, separators=(",", ":"))
        f.write("\n")
    print("scenes:", len(watch.values), "properties x", len(frames), "frames")


def keys(out, tag):
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    steps = keying_scenes(None)
    bpy.ops.wm.save_as_mainfile(filepath="%s/%s_keying.blend" % (out, tag), compress=True)
    with open("%s/%s_keying.json" % (out, tag), "w", newline="\n") as f:
        json.dump(steps, f, separators=(",", ":"))
        f.write("\n")
    print("keying:", sum(len(v) for v in steps.values()), "steps")


def old(out, tag):
    """A file of a Blender before 4.4: Actions without slots, with groups of their own."""
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    r = random.Random(21)
    for i in range(6):
        ob = new_object("old.%d" % i)
        ob["custom"] = 1.0
        actions = []
        for a in range(2):
            action = bpy.data.actions.new("Old.%d.%d" % (i, a))
            paths = TRANSFORMS + [('["custom"]', 1, -1.0, 1.0)]
            if a == 0:
                r.shuffle(paths)
            for path, length, low, high in paths:
                for e in range(length):
                    group = r.choice(["Group A", "Group B", ""])
                    if path == "scale" and e == 1:
                        group = ""
                    fc = action.fcurves.new(path, index=e, action_group=group)
                    for k in range(4):
                        key = fc.keyframe_points.insert(1.0 + k * r.uniform(3.0, 9.0), r.uniform(low, high))
                        key.interpolation = r.choice(IPOS)
                    if r.random() < 0.3:
                        add_modifier(fc, r.choice(["CYCLES", "STEPPED", "FNGENERATOR"]))
                    fc.update()
            actions.append(action)
        ad = ob.animation_data_create()
        if i < 2 or i == 5:
            # The last two share one Action.
            ad.action = actions[0] if i != 5 else bpy.data.actions["Old.0.0"]
        else:
            for action in actions:
                strip = ad.nla_tracks.new().strips.new("Strip", 3, action)
                strip.blend_type = r.choice(["REPLACE", "ADD", "COMBINE"])
                strip.extrapolation = r.choice(["HOLD", "HOLD_FORWARD"])
                strip.blend_in = 4.0
                strip.repeat = r.choice([1.0, 2.0])
        if i > 2:
            fc = ob.driver_add("delta_location", 0)
            while fc.modifiers:
                fc.modifiers.remove(fc.modifiers[0])
            v = fc.driver.variables.new()
            v.targets[0].id = bpy.data.objects["old.0"]
            v.targets[0].data_path = "location[%d]" % (i % 3)
            fc.driver.expression = "var * 2 + frame / 10"
    bpy.ops.wm.save_as_mainfile(filepath="%s/%s_oldanim.blend" % (out, tag), compress=True)


def old_values(out, tag):
    """What this Blender makes of such a file."""
    bpy.ops.wm.open_mainfile(filepath="%s/%s_oldanim.blend" % (out, tag))
    watch = Watch()
    for ob in bpy.data.objects:
        watch.add(ob, "location", "rotation_euler", "scale", '["custom"]', "delta_location")
    frames = [-3.0 + 1.75 * i for i in range(30)]
    for f in frames:
        bpy.context.scene.frame_set(math.floor(f), subframe=f - math.floor(f))
        watch.read(bpy.context.evaluated_depsgraph_get())
    actions = {}
    for a in bpy.data.actions:
        bag = a.layers[0].strips[0].channelbags[0]
        actions[a.name] = {"slots": [s.identifier for s in a.slots], "layers": [x.name for x in a.layers],
                           "fcurves": [[fc.data_path, fc.array_index, fc.group.name if fc.group else ""]
                                       for fc in bag.fcurves]}
    uses = {ob.name: ob.animation_data.action_slot.identifier if ob.animation_data.action_slot else ""
            for ob in bpy.data.objects}
    with open("%s/%s_oldanim.json" % (out, tag), "w", newline="\n") as f:
        json.dump({"frames": frames, "values": {k: floats_hex(v) for k, v in watch.values.items()},
                   "actions": actions, "slots": uses}, f, separators=(",", ":"))
        f.write("\n")
    print("old:", tag, len(watch.values), "properties")


def rig(out, tag, bones=1000, keys=100000, nla=0, free=0):
    """A chain-free armature with keys on every channel of every bone, and Blender's times. With automatic
    handles a third of the way to the next key, finding the place on a curve is a division; with FREE ones
    of any length it takes the root of a cubic."""
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    arm = bpy.data.armatures.new("Rig")
    ob = bpy.data.objects.new("Rig", arm)
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    for i in range(bones):
        b = arm.edit_bones.new("Bone.%04d" % i)
        b.head = (i % 40, i // 40, 0.0)
        b.tail = (i % 40, i // 40, 0.5)
    bpy.ops.object.mode_set(mode="OBJECT")
    r = random.Random(5)
    channels = [("location", 3, -1.0, 1.0), ("rotation_quaternion", 4, -1.0, 1.0), ("scale", 3, 0.5, 1.5)]
    per_curve = max(2, round(keys / (bones * 10)))
    actions = []
    for a in range(1 + nla):
        action = bpy.data.actions.new("Rig.%d" % a)
        slot = action.slots.new(id_type="OBJECT", name="Rig")
        bag = action.layers.new("Layer").strips.new(type="KEYFRAME").channelbag(slot, ensure=True)
        for i in range(bones):
            for path, length, low, high in channels:
                for e in range(length):
                    fc = bag.fcurves.new('pose.bones["Bone.%04d"].%s' % (i, path), index=e)
                    fc.keyframe_points.add(per_curve)
                    co = []
                    for k in range(per_curve):
                        co += [1.0 + k * 240.0 / per_curve, r.uniform(low, high)]
                    fc.keyframe_points.foreach_set("co", co)
                    fc.keyframe_points.foreach_set("interpolation", [2] * per_curve)
                    if free:
                        for side in ("left", "right"):
                            reach = [-1.0 if side == "left" else 1.0, 0.0]
                            fc.keyframe_points.foreach_set("handle_%s_type" % side, [0] * per_curve)
                            fc.keyframe_points.foreach_set("handle_" + side, [
                                c + reach[n % 2] * r.uniform(1.0, 20.0) + (n % 2) * r.uniform(-0.3, 0.3)
                                for n, c in enumerate(co)])
                    fc.update()
        actions.append(action)
    ad = ob.animation_data_create()
    if nla:
        for i, action in enumerate(actions):
            strip = ad.nla_tracks.new().strips.new("Strip", 1, action)
            strip.blend_type = ["REPLACE", "COMBINE"][i > 0]
    else:
        ad.action = actions[0]
    arm.pose_position = "REST"
    path = "%s/%s_rig_%d_%d_%d_%d" % (out, tag, bones, keys, nla, free)
    bpy.ops.wm.save_as_mainfile(filepath=path + ".blend")

    scene = bpy.context.scene
    # The values too, so that the times are of work that gives the same.
    check = {"frames": [1.0, 8.0, 100.0, 133.0, 230.0], "values": []}
    for f in check["frames"]:
        scene.frame_set(int(f))
        pose = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).pose
        row = []
        for path_, length, _, _ in channels:
            values = [0.0] * (bones * length)
            pose.bones.foreach_get(path_, values)
            row.append(floats_hex(values))
        check["values"].append(row)
    with open(path + ".json", "w", newline="\n") as f:
        json.dump(check, f)

    def frames(n):
        times = []
        for f in range(n):
            t = time.perf_counter()
            scene.frame_set(1 + (f * 7) % 240)
            times.append(time.perf_counter() - t)
        times.sort()
        return times[len(times) // 2] * 1000.0

    for pose in ("REST", "POSE"):
        arm.pose_position = pose
        frames(5)
        animated = frames(120)
        ad.use_nla = False
        keep, ad.action = ad.action, None
        frames(5)
        # Without animation nothing would be evaluated: tag it as the animation does.
        times = []
        for _ in range(120):
            ob.update_tag(refresh={"OBJECT", "DATA"})
            t = time.perf_counter()
            scene.frame_set(scene.frame_current % 240 + 1)
            times.append(time.perf_counter() - t)
        times.sort()
        still = times[len(times) // 2] * 1000.0
        ad.use_nla = True
        ad.action = keep
        print("rig: %d bones, %d keys, %d NLA tracks, %s handles, %s position, %d threads: %.3f ms a frame, "
              "%.3f without animation" % (bones, keys, 1 + nla if nla else 0, ["automatic", "free"][free], pose,
                                          bpy.context.scene.render.threads, animated, still))


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    kind, out, tag = argv[:3]
    if kind == "fcurves":
        fcurves(out, tag)
    elif kind == "scenes":
        scenes(out, tag)
    elif kind == "keying":
        keys(out, tag)
    elif kind == "old":
        old(out, tag)
    elif kind == "old_values":
        old_values(out, tag)
    elif kind == "rig":
        rig(out, tag, *[int(a) for a in argv[3:]])
    else:
        raise SystemExit("unknown: " + kind)


main()
