# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Lists every property and function the interface's scripts read, by running them.

    blender.exe -b --factory-startup EVERYTHING.blend --python ui_reads.py -- OUT.txt.zst BLENDER_SRC

The headers, menus, panels and lists of `bl_ui` are drawn into a layout that only writes down what
it is given, with data that writes down what is asked of it. Each line of the output is
`Struct.property` (or `Struct.function()`), a tab, and the places that read it, with `!` after a
place when the property itself is shown there and not only read. The panels of modifiers and effects
are in C++: what they show is found in the source, by name.
"""

import collections
import os
import re
import sys
import types

import bpy
import zstandard

reads = collections.defaultdict(set)
errors = collections.Counter()
place = "?"
depth = 0


def owner_of(srna, name):
    """The struct that defines a property, of those a struct derives from."""
    while srna.base and name in srna.base.properties:
        srna = srna.base
    return srna.identifier


def srna_of(o):
    try:
        return o.bl_rna
    except AttributeError:
        return None


def record(o, name, shown=False):
    srna = srna_of(o)
    if srna is None:
        return
    if name in srna.properties:
        reads[f"{owner_of(srna, name)}.{name}"].add(place + ("!" if shown else ""))
    elif name in srna.functions:
        base = srna
        while base.base and name in base.base.functions:
            base = base.base
        reads[f"{base.identifier}.{name}()"].add(place)


def bare(x):
    if isinstance(x, (P, Ctx)):
        return object.__getattribute__(x, "_o")
    if type(x) in (list, tuple):
        return type(x)(bare(y) for y in x)
    return x


def wrap(v):
    if isinstance(v, (bpy.types.bpy_struct, bpy.types.bpy_prop_collection)) and type(v) is not P:
        return P(v)
    if type(v) in (list, tuple):
        return type(v)(wrap(x) for x in v)
    return v


class P:
    """Data that writes down what is asked of it."""

    __slots__ = ("_o",)

    def __init__(self, o):
        object.__setattr__(self, "_o", o)

    def __getattribute__(self, name):
        o = object.__getattribute__(self, "_o")
        if name == "_o":
            return o
        if name == "__class__":
            return type(o)
        record(o, name)
        # What Python adds to a type reads through the same eyes.
        for t in type(o).__mro__:
            f = t.__dict__.get(name)
            if isinstance(f, property):
                return wrap(f.fget(self))
            if isinstance(f, types.FunctionType):
                return types.MethodType(f, self)
        v = getattr(o, name)
        if v == 0 and name in {"ui_scale", "pixel_size", "ui_line_width", "wu"}:
            v = 1  # without a window there is no scale
        if callable(v) and not isinstance(v, (type, bpy.types.bpy_struct)):
            return lambda *a, **k: wrap(v(*[bare(x) for x in a], **{n: bare(x) for n, x in k.items()}))
        return wrap(v)

    def __setattr__(self, name, value):
        pass  # drawing changes nothing here

    def __getitem__(self, i):
        return wrap(self._o[i])

    def __iter__(self):
        return (wrap(x) for x in self._o)

    def __len__(self):
        return len(self._o)

    def __bool__(self):
        return bool(self._o)

    def __contains__(self, x):
        return bare(x) in self._o

    def __eq__(self, x):
        return self._o == bare(x)

    def __hash__(self):
        return hash(self._o)

    def __repr__(self):
        return repr(self._o)


class Ctx:
    """A context with some members of our own."""

    def __init__(self, members):
        object.__setattr__(self, "_o", bpy.context)
        object.__setattr__(self, "members", members)

    def __getattr__(self, name):
        members = object.__getattribute__(self, "members")
        if name in members:
            return wrap(members[name])
        if name in bpy.types.Context.bl_rna.properties:
            reads[f"Context.{name}"].add(place)
        if name == "path_resolve":
            return self.resolve
        v = getattr(bpy.context, name)
        return v if callable(v) and not isinstance(v, bpy.types.bpy_struct) else wrap(v)


    def resolve(self, path, coerce=True):
        v = self
        for part in path.split("."):
            v = getattr(v, part)
        return v


class Anything:
    """An operator's properties: takes whatever is set."""

    def __getattr__(self, name):
        return Anything()

    def __setattr__(self, name, value):
        pass

    def __call__(self, *a, **k):
        return Anything()


class Layout:
    """A layout that draws nothing but writes down what it is given."""

    def __init__(self, ctx):
        object.__setattr__(self, "ctx", ctx)
        object.__setattr__(self, "values", {})

    def __setattr__(self, name, value):
        self.values[name] = value

    def __getattr__(self, name):
        if name in ("ctx", "values"):
            return object.__getattribute__(self, name)
        if name in self.values:
            return self.values[name]
        p = bpy.types.UILayout.bl_rna.properties.get(name)
        if p:
            return getattr(p, "default", None)

        def call(*a, **k):
            return self.called(name, a, k)
        return call

    def called(self, name, a, k):
        args = list(a) + list(k.values())
        for x, y in zip(args, args[1:]):
            if type(x) is P and isinstance(y, str):
                record(x._o, y, True)
        if name in ("prop", "prop_enum", "prop_search", "template_ID") and "data" in k and "property" in k:
            record(bare(k["data"]), k["property"], True)
        if name == "context_pointer_set":
            self.ctx.members[args[0]] = bare(args[1])
        elif name in ("menu", "menu_contents") and args:
            draw_menu(args[0], self.ctx)
        elif name == "popover":
            t = getattr(bpy.types, k.get("panel", args[0] if args else ""), None)
            if t:
                draw(t, self.ctx)
        elif name == "template_list":
            draw_list(a, k, self.ctx, self)
        if name in ("panel", "panel_prop"):
            return Layout(self.ctx), Layout(self.ctx)
        if name in ("operator", "operator_menu_enum", "operator_menu_hold"):
            return Anything()
        if name in ("icon", "enum_item_icon"):
            return 0
        if name.startswith("enum_item"):
            return ""
        return Layout(self.ctx)


def me(cls, layout):
    """Something to draw as: what the class has, and the layout."""
    class Self:
        def __getattr__(self, name):
            if name == "layout":
                return layout
            if name == "bl_rna" or name.startswith("__"):
                raise AttributeError(name)
            for t in cls.__mro__:
                if name in t.__dict__:
                    f = t.__dict__[name]
                    if isinstance(f, types.FunctionType):
                        return types.MethodType(f, self)
                    if isinstance(f, staticmethod):
                        return f.__func__
                    if isinstance(f, classmethod):
                        return types.MethodType(f.__func__, cls)
                    if isinstance(f, property):
                        return f.fget(self)
                    return f
            p = cls.bl_rna.properties.get(name)
            if p is None:
                raise AttributeError(name)
            if p.type == "ENUM" and p.is_enum_flag:
                return set(p.default_flag)
            return custom if name == "custom_data" else getattr(p, "default", None)
    return Self()


drawing = []
custom = None  # what a panel of an item of a list is for (`Panel.custom_data`)


def guarded(what, f, *a):
    try:
        return f(*a)
    except Exception as e:
        errors[f"{what}: {type(e).__name__}: {str(e).splitlines()[0][:110] if str(e) else ''}"] += 1


ITEM_PANELS = ("_PT_b", "AS_pt_")


def draw(cls, ctx):
    """Draws a panel, menu or header, when it would be shown."""
    if cls in drawing or len(drawing) > 12:
        return
    drawing.append(cls)
    try:
        if custom is None and any(x in cls.__name__ for x in ITEM_PANELS):
            return
        poll = getattr(cls, "poll", None)
        if isinstance(poll, types.MethodType) and not guarded(cls.__name__ + ".poll", poll, ctx):
            return
        s = me(cls, Layout(ctx))
        for name in ("draw_header", "draw_header_preset", "draw"):
            for t in cls.__mro__:
                f = t.__dict__.get(name)
                if isinstance(f, types.FunctionType):
                    for g in getattr(f, "_draw_funcs", None) or [f]:
                        guarded(f"{cls.__name__}.{name}", g, s, ctx)
                    break
    finally:
        drawing.pop()


def draw_menu(name, ctx):
    t = getattr(bpy.types, name, None)
    if t:
        draw(t, ctx)


def draw_list(a, k, ctx, layout):
    names = ("listtype_name", "list_id", "dataptr", "propname", "active_dataptr", "active_propname")
    k = dict(zip(names, a)) | k
    cls = getattr(bpy.types, k["listtype_name"], None)
    if not cls or not k.get("dataptr"):
        return
    s = me(cls, layout)
    s.use_filter_show, s.filter_name, s.layout_type, s.bitflag_filter_item = True, "", "DEFAULT", 1 << 30
    items = getattr(bare(k["dataptr"]), k["propname"], ())
    if hasattr(cls, "filter_items"):
        guarded(cls.__name__ + ".filter_items", cls.filter_items, s, ctx, k["dataptr"], k["propname"])
    if hasattr(cls, "draw_filter"):
        guarded(cls.__name__ + ".draw_filter", cls.draw_filter, s, ctx, Layout(ctx))
    for i, x in enumerate(items):
        if i < 8 and hasattr(cls, "draw_item"):
            n = cls.draw_item.__code__.co_argcount
            args = [s, ctx, Layout(ctx), k["dataptr"], wrap(x), 0, k["active_dataptr"], k["active_propname"], i, 0]
            guarded(cls.__name__ + ".draw_item", cls.draw_item, *args[:n])


def classes(base):
    for t in base.__subclasses__():
        yield t
        yield from classes(t)


def of_space(base, space):
    seen = set()
    for t in classes(base):
        if getattr(t, "bl_space_type", None) == space and getattr(t, "is_registered", True) and t not in seen:
            seen.add(t)
            yield t


OBJECT_DATA = {
    "MESH": "mesh", "ARMATURE": "armature", "LATTICE": "lattice", "CURVE": "curve", "SURFACE": "curve", "FONT": "curve",
    "META": "meta_ball", "LIGHT": "light", "SPEAKER": "speaker", "LIGHT_PROBE": "lightprobe", "CAMERA": "camera",
    "CURVES": "curves", "POINTCLOUD": "pointcloud", "VOLUME": "volume", "GREASEPENCIL": "grease_pencil",
}


def buttons_members(ob):
    """`buttons_context`: what the Properties editor adds for an active object."""
    scene = bpy.context.scene
    m = {"object": ob, "active_object": ob, "world": scene.world, "collection": bpy.context.view_layer.active_layer_collection.collection}
    for n in ("mesh", "armature", "lattice", "curve", "meta_ball", "light", "speaker", "lightprobe", "camera", "curves", "pointcloud",
              "volume", "grease_pencil", "material", "material_slot", "texture", "texture_user", "texture_user_property", "texture_node",
              "texture_slot", "bone", "edit_bone", "pose_bone", "particle_system", "particle_system_editable", "particle_settings", "cloth",
              "soft_body", "fluid", "collision", "brush", "dynamic_paint", "line_style", "gpencil", "strip", "strip_modifier"):
        m[n] = None
    if ob:
        if ob.type in OBJECT_DATA:
            m[OBJECT_DATA[ob.type]] = ob.data
        m["material"] = ob.active_material
        m["material_slot"] = ob.material_slots[ob.active_material_index] if ob.material_slots else None
        for md in ob.modifiers:
            key = {"CLOTH": "cloth", "SOFT_BODY": "soft_body", "FLUID": "fluid", "COLLISION": "collision", "DYNAMIC_PAINT": "dynamic_paint"}
            if md.type in key:
                m[key[md.type]] = md
        if ob.particle_systems:
            m["particle_system"] = m["particle_system_editable"] = ob.particle_systems.active or ob.particle_systems[0]
            m["particle_settings"] = m["particle_system"].settings
        if ob.type == "ARMATURE" and ob.data.bones:
            m["bone"], m["pose_bone"] = ob.data.bones[1], ob.pose.bones[1]
    for ls in bpy.data.linestyles:
        if ls.color_modifiers:
            m["line_style"] = ls
    return m


class Bpy(types.ModuleType):
    """`bpy` for the scripts, with a context that writes down."""

    def __getattr__(self, name):
        return getattr(bpy, name)


import bl_ui  # noqa: E402

current = Bpy("bpy")
for name, mod in list(sys.modules.items()):
    if name.startswith("bl_ui") and getattr(mod, "bpy", None) is bpy:
        mod.bpy = current


def run(label, space, members, region="WINDOW", only=None):
    """Draws all of one kind of editor."""
    global place
    win = bpy.context.window_manager.windows[0]
    for screen in bpy.data.screens:
        area = next((a for a in screen.areas if a.type == space), None)
        if area:
            break
    else:
        area = screen.areas[0]  # the window's own areas are out of a script's reach
    place = label
    region = next((r for r in area.regions if r.type == region), area.regions[0])
    ctx = Ctx(dict(members, area=area, space_data=area.spaces.active, region=region, screen=screen))
    current.context = ctx
    for base in (bpy.types.Header, bpy.types.Panel):
        for cls in of_space(base, space):
            if only is None or only(cls):
                draw(cls, ctx)


scene, layer = bpy.context.scene, bpy.context.view_layer
objects = list(scene.objects)
TABS = ("", "tool", "render", "output", "view_layer", "scene", "world", "object", "modifier", "data", "material", "constraint",
        "bone", "bone_constraint", "particle", "physics", "shaderfx", "texture", "collection")
engines = [e for e in ("BLENDER_EEVEE", "BLENDER_WORKBENCH")]
for ob in objects:
    layer.objects.active = ob
    members = buttons_members(ob)
    for engine in engines:
        scene.render.engine = engine
        members["engine"] = engine
        for tab in TABS:
            run("properties/" + (tab or "header"), "PROPERTIES", members, only=lambda c: getattr(c, "bl_context", "").lower() == tab)
        if ob is objects[0] or engine == engines[0]:
            base = {"active_object": ob, "object": ob, "engine": engine}
            for kind, only in (("header", lambda c: issubclass(c, bpy.types.Header)),
                               ("sidebar", lambda c: not issubclass(c, bpy.types.Header))):
                run("view3d/" + kind, "VIEW_3D", base, only=only)
scene.render.engine = engines[0]
for mat in bpy.data.materials:
    run("properties/material", "PROPERTIES", buttons_members(objects[0]) | {"material": mat},
        only=lambda c: getattr(c, "bl_context", "") == "material")
for tex in bpy.data.textures:
    run("properties/texture", "PROPERTIES", buttons_members(objects[0]) | {"texture": tex},
        only=lambda c: getattr(c, "bl_context", "") == "texture")

# The panels of each constraint, for the bones' too.
for ob in objects:
    for owner, start in [(ob, "OBJECT_PT_b")] + ([(b, "BONE_PT_b") for b in ob.pose.bones] if ob.pose else []):
        for con in owner.constraints:
            custom = P(con)
            kind = con.bl_rna.identifier.lower().replace("constraint", "")
            for cls in of_space(bpy.types.Panel, "PROPERTIES"):
                if cls.__name__.startswith(start):
                    place = "properties/constraint"
                    before = sum(errors.values())
                    kept = errors.copy()
                    draw(cls, Ctx(buttons_members(ob) | {"constraint": con}))
                    if sum(errors.values()) != before:
                        errors = kept  # the panel of another kind
custom = None

# The modes of the kinds of objects that have more than one.
for ob in objects:
    for mode in ("EDIT", "SCULPT", "VERTEX_PAINT", "WEIGHT_PAINT", "TEXTURE_PAINT", "POSE", "PARTICLE_EDIT", "SCULPT_CURVES",
                 "PAINT_GREASE_PENCIL", "SCULPT_GREASE_PENCIL", "WEIGHT_GREASE_PENCIL", "VERTEX_GREASE_PENCIL"):
        layer.objects.active = ob
        try:
            bpy.ops.object.mode_set(mode=mode)
        except (TypeError, RuntimeError):
            continue
        if ob.mode == mode:
            m = buttons_members(ob)
            run("view3d/" + mode.lower(), "VIEW_3D", {"active_object": ob, "object": ob, "edit_object": ob if mode == "EDIT" else None})
            for tab in ("tool", "data", "bone"):
                run("properties/" + tab, "PROPERTIES", m, only=lambda c: getattr(c, "bl_context", "").lower() == tab)
        bpy.ops.object.mode_set(mode="OBJECT")
for space, label in (("OUTLINER", "outliner"), ("DOPESHEET_EDITOR", "timeline"), ("STATUSBAR", "statusbar"), ("TOPBAR", "topbar")):
    run(label, space, {})
    if space == "DOPESHEET_EDITOR":
        for sc in bpy.data.screens:
            for a in sc.areas:
                if a.type == space:
                    for mode in ("TIMELINE", "DOPESHEET", "ACTION", "SHAPEKEY", "GPENCIL"):
                        try:
                            a.spaces.active.mode = mode
                        except TypeError:
                            continue
                        place = label
                        ctx = Ctx({"area": a, "space_data": a.spaces.active, "region": a.regions[0], "screen": sc})
                        current.context = ctx
                        for base in (bpy.types.Header, bpy.types.Panel):
                            for cls in of_space(base, space):
                                draw(cls, ctx)
    if space == "OUTLINER":
        for sc in bpy.data.screens:
            for a in sc.areas:
                if a.type == space:
                    for mode in bpy.types.SpaceOutliner.bl_rna.properties["display_mode"].enum_items.keys():
                        try:
                            a.spaces.active.display_mode = mode
                        except TypeError:
                            continue
                        ctx = Ctx({"area": a, "space_data": a.spaces.active, "region": a.regions[0], "screen": sc})
                        current.context = ctx
                        for base in (bpy.types.Header, bpy.types.Panel):
                            for cls in of_space(base, space):
                                draw(cls, ctx)

# The panels in C++: each file is of one struct, `srna` of its type.
out, src = sys.argv[sys.argv.index("--") + 1:][:2]
NAMED = re.compile(r"""(?:\bprop(?:_search|_enum|_menu_enum)?|panel_prop\w*|template_\w+|RNA_\w+_get|\w+_panel\w*|decorator)\(
                   [^;"]*?\bptr\w*,\s*"(\w+)\"""", re.X)
for folder in ("modifiers/intern", "shader_fx/intern"):
    base = os.path.join(src, "source/blender", folder)
    for n in sorted(x for x in os.listdir(base) if x.endswith(".cc")):
        text = open(os.path.join(base, n), encoding="utf-8").read()
        kinds = re.findall(r"/\*srna\*/ &?RNA_(\w+)", text)
        place = "properties/" + ("modifier" if "modifiers" in folder else "shaderfx")
        for name in NAMED.findall(text):
            for kind in kinds or ["Modifier", "ShaderFx"]:
                srna = getattr(bpy.types, kind).bl_rna if hasattr(bpy.types, kind) else None
                if srna and name in srna.properties:
                    reads[f"{owner_of(srna, name)}.{name}"].add(place + "!")

lines = "".join(f"{k}\t{','.join(sorted(reads[k]))}\n" for k in sorted(reads))
with open(out, "wb") as fh:
    fh.write(zstandard.ZstdCompressor(level=19).compress(lines.encode()))
print("wrote", len(reads), "reads;", sum(errors.values()), "failures of", len(errors), "kinds")
for k, n in errors.most_common(60):
    print("  ", n, k)
