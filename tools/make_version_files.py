# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Make the themed test files for versioning with real Blenders: one theme per file and version.

Outside Blender, this drives every portable Blender it is given, one at a time, in the background:

    python make_version_files.py --tools DIR_WITH_PORTABLE_BLENDERS --work NEUTRAL_DIR --out tests/data/versions
                                 [--versions 2.80,2.93,3.6,4.2,4.5,5.0] [--themes nodes_shader,rig,...]

NEUTRAL_DIR must not name anyone (C:\Users\Public\blendercraft-versions): Blender writes the save
path, the home folder and its own install path into files, so home, temp, the save folder and a
junction to each Blender all live there. `crates/blenloader/tests/user_paths.rs` checks the result.

Inside Blender (`blender -b --factory-startup --python make_version_files.py -- OUT_DIR TAG THEME...`)
it builds each theme from the factory start-up file and saves OUT_DIR/TAG_THEME.blend, compressed.

Builders go over what the running version offers (every modifier, constraint, strip, node, brush
tool... of its own RNA), in several variants: as created, with settings moved off their defaults,
and (for nodes) linked up. What a version lacks is skipped, and said on a line starting `skip`.
Must run on every Blender from 2.80 on (Python 3.7). Uses only data made here: nothing of anyone's.
"""

import os
import sys

try:
    import bpy
except ImportError:
    bpy = None


# ---------------------------------------------------------------------------------------------
# Outside Blender: the driver.

def drive():
    import argparse
    import shutil
    import subprocess

    ap = argparse.ArgumentParser()
    ap.add_argument("--tools", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--versions", default="2.80,2.93,3.6,4.2,4.5,5.0")
    ap.add_argument("--themes", default="")
    a = ap.parse_args()
    for sub in ("home", "tmp", "user", "out", "script"):
        os.makedirs(os.path.join(a.work, sub), exist_ok=True)
    os.makedirs(a.out, exist_ok=True)
    script = os.path.join(a.work, "script", "make_version_files.py")
    shutil.copyfile(os.path.abspath(__file__), script)
    home = os.path.join(a.work, "home")
    env = dict(os.environ)
    env.update({"USERPROFILE": home, "HOME": home, "HOMEDRIVE": home[:2], "HOMEPATH": home[2:],
                "TEMP": os.path.join(a.work, "tmp"), "TMP": os.path.join(a.work, "tmp"),
                "APPDATA": os.path.join(home, "AppData"), "LOCALAPPDATA": os.path.join(home, "LocalAppData")})
    for var, sub in (("RESOURCES", ""), ("CONFIG", "config"), ("SCRIPTS", "scripts"),
                     ("DATAFILES", "datafiles"), ("EXTENSIONS", "extensions")):
        env["BLENDER_USER_" + var] = os.path.join(a.work, "user", sub)
    folders = os.listdir(a.tools)
    failed = 0
    for version in a.versions.split(","):
        folder = [f for f in folders if f.startswith("blender-" + version) and "windows" in f]
        if not folder:
            print("no Blender %s in %s" % (version, a.tools))
            failed += 1
            continue
        major, minor = version.split(".")
        tag = "v%d%02d" % (int(major), int(minor))
        link = os.path.join(a.work, "b" + tag[1:])
        if not os.path.exists(link):
            subprocess.run(["cmd", "/c", "mklink", "/J", link, os.path.join(a.tools, folder[0])], check=True,
                           stdout=subprocess.DEVNULL)
        themes = [t for t in a.themes.split(",") if t] or THEME_ORDER
        for theme in themes:
            target = os.path.join(a.work, "out", "%s_%s.blend" % (tag, theme))
            if os.path.exists(target):
                os.remove(target)
            cmd = [os.path.join(link, "blender.exe"), "-b", "--factory-startup", "-noaudio",
                   "--python-exit-code", "1", "--python", script, "--", os.path.join(a.work, "out"), tag, theme]
            p = subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=1200, errors="replace",
                               creationflags=0x00004000 if os.name == "nt" else 0)
            with open(os.path.join(a.work, "out", "%s_%s.log" % (tag, theme)), "w", encoding="utf-8") as f:
                f.write(p.stdout + p.stderr)
            # The file counts once saved: some versions crash when they quit afterwards.
            if "\nsaved " not in p.stdout or not os.path.exists(target):
                print("%s %s: not made (exit %s)" % (tag, theme, p.returncode))
                continue
            skips = [s for s in p.stdout.splitlines() if s.startswith("skip")]
            for f in os.listdir(os.path.join(a.work, "out")):
                if f.startswith("%s_%s" % (tag, theme)) and f.endswith(".blend"):
                    shutil.copyfile(os.path.join(a.work, "out", f), os.path.join(a.out, f))
                    print("%s: %d bytes, %d skipped" % (f, os.path.getsize(os.path.join(a.out, f)), len(skips)))
    return 1 if failed else 0


# ---------------------------------------------------------------------------------------------
# Inside Blender: helpers.

TRACE = os.environ.get("VERSION_FILES_TRACE")


def skip(label, why):
    print("skip %s: %s" % (label, str(why).strip().splitlines()[-1] if str(why).strip() else type(why).__name__))


def attempt(label, fn, *args, **kwargs):
    """Runs `fn`; a failure (the version lacks it) is said and skipped."""
    if TRACE:
        print("try", label, args[1:] if args else "", flush=True)
    try:
        return fn(*args, **kwargs)
    except Exception as e:  # noqa: BLE001
        skip(label, e)
        return None


def version():
    return bpy.app.version[0] * 100 + bpy.app.version[1]


def enum_items(struct, prop):
    """The identifiers of an enum property of an RNA type, () when there is none."""
    try:
        return [i.identifier for i in struct.bl_rna.properties[prop].enum_items]
    except (KeyError, AttributeError):
        return []


# Properties left alone when varying settings: identity, interface state, and values that ask for
# heavy work or files.
KEEP = {
    # Such a data-block is not saved.
    "is_runtime_data",
    "name", "type", "rna_type", "bl_idname", "label", "width", "width_hidden", "height", "location", "dimensions",
    "parent", "select", "show_expanded", "show_preview", "show_options", "hide", "mute", "is_active", "active",
    "use_fake_user", "levels", "render_levels", "sculpt_levels", "total_levels", "resolution", "spatial_size",
    "iterations", "viewport_resolution", "subdivisions", "octree_depth", "use_dynamic_bind", "filepath", "directory",
    "object", "frame_final_duration", "frame_final_start", "frame_final_end", "channel", "frame_start", "tag",
    "is_in_family", "is_override_data", "show_in_editmode", "show_viewport", "show_render", "use_pin_to_last",
    "frame_duration", "warning_propagation", "persistent_uid", "data_type_items",
    # 2.93 reads a missing texture slot when this is set.
    "paint_active_slot",
}


def vary(obj, n, label="", keep=()):
    """Moves the simple settings of `obj` off their defaults: enums to their `n`-th choice, flags
    flipped (every `n + 1`-th one), numbers up a little."""
    flags = 0
    for prop in obj.bl_rna.properties:
        key = prop.identifier
        if TRACE:
            print("vary", type(obj).__name__, key, flush=True)
        if prop.is_readonly or key in KEEP or key in keep or key.startswith("bl_"):
            continue
        try:
            value = getattr(obj, key)
            if prop.type == "ENUM":
                items = [i.identifier for i in prop.enum_items]
                if prop.is_enum_flag:
                    setattr(obj, key, set(items[:n + 1]))
                elif len(items) > 1:
                    at = items.index(value) if value in items else 0
                    setattr(obj, key, items[(at + n) % len(items)])
            elif prop.type == "BOOLEAN":
                flags += 1
                if flags % (n + 1) == 0 and not getattr(prop, "is_array", False):
                    setattr(obj, key, not value)
            elif prop.type == "INT" and not getattr(prop, "is_array", False):
                setattr(obj, key, min(value + n, prop.soft_max))
            elif prop.type == "FLOAT":
                if getattr(prop, "is_array", False):
                    setattr(obj, key, [min(x + 0.125 * n, prop.soft_max) for x in value])
                else:
                    setattr(obj, key, min(value + 0.0625 * n, prop.soft_max))
        except Exception:  # noqa: BLE001 - what can't be set stays as it is
            pass


def override(**kw):
    """Runs an operator with a changed context on every version."""
    ctx = bpy.context.copy()
    ctx.update(kw)

    class Run:
        def __init__(self, op):
            self.op = op

        def __call__(self, *args, **kwargs):
            if hasattr(bpy.context, "temp_override"):
                with bpy.context.temp_override(**kw):
                    return self.op(*args, **kwargs)
            return self.op(ctx, *args, **kwargs)

    return Run


def clear_scene():
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    for coll in ("meshes", "materials", "lights", "cameras"):
        data = getattr(bpy.data, coll)
        for d in list(data):
            data.remove(d)


def slim(keep_brushes=False):
    """Drops what every file would repeat: all workspaces but one, and the brushes."""
    for ws in list(bpy.data.workspaces):
        if ws != bpy.context.workspace and len(bpy.data.workspaces) > 1:
            attempt("workspace.delete", lambda ws=ws: override(workspace=ws)(bpy.ops.workspace.delete)())
    if version() >= 290:
        attempt("workspaces", bpy.data.batch_remove, [w for w in bpy.data.workspaces if w != bpy.context.workspace])
    if not keep_brushes:
        for br in list(bpy.data.brushes):
            bpy.data.brushes.remove(br)


def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob


def new_object(name, data):
    return link(bpy.data.objects.new(name, data))


def grid_mesh(name, n=4):
    """A small grid with a UV map, a colour attribute, a vertex group's worth of points."""
    me = bpy.data.meshes.new(name)
    verts = [(x / (n - 1) * 2 - 1, y / (n - 1) * 2 - 1, 0.1 * ((x * y) % 3)) for y in range(n) for x in range(n)]
    faces = [(y * n + x, y * n + x + 1, (y + 1) * n + x + 1, (y + 1) * n + x) for y in range(n - 1) for x in range(n - 1)]
    me.from_pydata(verts, [], faces)
    me.uv_layers.new(name="UVMap")
    me.update()
    return me


def set_active(ob):
    bpy.context.view_layer.objects.active = ob
    for o in bpy.context.view_layer.objects:
        o.select_set(o == ob)


def image(name="Img", size=4):
    im = bpy.data.images.get(name)
    if im is None:
        im = bpy.data.images.new(name, size, size)
        im.generated_color = (0.2, 0.4, 0.6, 1.0)
    return im


def set_context_frame(a, b):
    bpy.context.scene.frame_start, bpy.context.scene.frame_end = a, b


# ---------------------------------------------------------------------------------------------
# Themes.

SOCKET_SOURCES = [
    ("NodeSocketFloat", "VALUE"), ("NodeSocketVector", "VECTOR"), ("NodeSocketColor", "RGBA"),
    ("NodeSocketShader", "SHADER"), ("NodeSocketInt", "INT"), ("NodeSocketBool", "BOOLEAN"),
    ("NodeSocketString", "STRING"), ("NodeSocketGeometry", "GEOMETRY"), ("NodeSocketObject", "OBJECT"),
    ("NodeSocketCollection", "COLLECTION"), ("NodeSocketMaterial", "MATERIAL"), ("NodeSocketImage", "IMAGE"),
    ("NodeSocketTexture", "TEXTURE"), ("NodeSocketRotation", "ROTATION"), ("NodeSocketMatrix", "MATRIX"),
    ("NodeSocketMenu", "MENU"),
]


def group_socket(tree, name, kind, in_out):
    """Adds a group input or output on every version; None when the kind does not exist."""
    try:
        if hasattr(tree, "interface"):
            return tree.interface.new_socket(name=name, in_out=in_out, socket_type=kind)
        return (tree.inputs if in_out == "INPUT" else tree.outputs).new(kind, name)
    except Exception:  # noqa: BLE001
        return None


def node_ids(prefixes):
    skipped = {"NodeGroupInput", "NodeGroupOutput", "NodeFrame", "NodeReroute", "NodeGroup"}
    out = []
    for name in sorted(dir(bpy.types)):
        if not name.startswith(prefixes) or name in skipped or name.endswith(("Group", "Tree", "Custom", "Base")):
            continue
        cls = getattr(bpy.types, name, None)
        try:
            if cls is None or not issubclass(cls, bpy.types.Node) or not cls.is_registered_node_type():
                continue
        except Exception:  # noqa: BLE001
            continue
        out.append(name)
    return out


def fill_inputs(node, n):
    """Moves unlinked input values off their defaults."""
    for k, sock in enumerate(node.inputs):
        try:
            if sock.is_linked or not hasattr(sock, "default_value"):
                continue
            v = sock.default_value
            if isinstance(v, bool):
                sock.default_value = not v
            elif isinstance(v, int):
                sock.default_value = v + 1
            elif isinstance(v, float):
                sock.default_value = v + 0.0625 * (n + k % 4)
            elif isinstance(v, str) and sock.type == "STRING":
                sock.default_value = "text%d" % k
            elif hasattr(v, "__len__"):
                sock.default_value = [x + 0.0625 * (n + j) for j, x in enumerate(v)]
        except Exception:  # noqa: BLE001
            pass


def all_nodes(tree, prefixes, label):
    """Every node type three times: as created, varied, and varied otherwise with links."""
    gi = attempt(label, tree.nodes.new, "NodeGroupInput")
    sources = {}
    if gi is not None:
        for kind, typ in SOCKET_SOURCES:
            group_socket(tree, "In " + typ.title(), kind, "INPUT")
        for s in gi.outputs:
            if s.type not in sources and s.type != "CUSTOM":
                sources[s.type] = s
    pending = {}
    ids = node_ids(prefixes)
    if version() < 300:
        # 5.3.1 crashes reading a linked Triangulate node of 2.93 (the step of 4.4).
        ids = [i for i in ids if i != "GeometryNodeTriangulate"]
    for k, idname in enumerate(ids):
        for variant in range(3):
            try:
                node = tree.nodes.new(idname)
            except Exception as e:  # noqa: BLE001 - not for this tree type
                if variant == 0:
                    skip("%s node %s" % (label, idname), e)
                break
            node.name = "%s.%d" % (idname, variant)
            node.location = (200 * (k % 20), -300 * (k // 20) - 5000 * variant)
            if variant == 0:
                continue
            vary(node, variant, idname)
            fill_inputs(node, variant)
            if variant == 2:
                for sock in node.inputs:
                    src = pending.pop(sock.type, None) or sources.get(sock.type)
                    if src is not None and sock.enabled:
                        try:
                            tree.links.new(src, sock)
                        except Exception:  # noqa: BLE001
                            pass
                for sock in node.outputs:
                    if sock.enabled and sock.type != "CUSTOM":
                        pending[sock.type] = sock
    go = attempt(label, tree.nodes.new, "NodeGroupOutput")
    if go is not None:
        for kind, typ in SOCKET_SOURCES:
            if typ in pending and group_socket(tree, "Out " + typ.title(), kind, "OUTPUT") is not None:
                dst = [s for s in go.inputs if s.type == typ]
                if dst:
                    attempt(label, tree.links.new, pending[typ], dst[0])
    # Zones, frames, reroutes.
    for a, b in (("GeometryNodeSimulationInput", "GeometryNodeSimulationOutput"),
                 ("GeometryNodeRepeatInput", "GeometryNodeRepeatOutput"),
                 ("GeometryNodeForeachGeometryElementInput", "GeometryNodeForeachGeometryElementOutput")):
        if a in ids and b in ids:
            ni, no = attempt(a, tree.nodes.new, a), attempt(b, tree.nodes.new, b)
            if ni and no:
                ni.name, no.name = a + ".zone", b + ".zone"
                attempt(a, ni.pair_with_output, no)
    frame = attempt(label, tree.nodes.new, "NodeFrame")
    reroute = attempt(label, tree.nodes.new, "NodeReroute")
    if frame and reroute:
        frame.label = "Frame"
        reroute.parent = frame
        if "VALUE" in sources:
            attempt(label, tree.links.new, sources["VALUE"], reroute.inputs[0])
    return ids


def drive_and_key(idb, paths, action_name=None):
    """Keys the given (data path, index) pairs on `idb` at two frames and puts a driver on the last."""
    for path, index in paths:
        for frame, extra in ((1, 0.0), (20, 0.5)):
            try:
                idb.keyframe_insert(path, index=index, frame=frame)
            except Exception as e:  # noqa: BLE001
                skip("key " + path, e)
    if idb.animation_data and idb.animation_data.action and action_name:
        idb.animation_data.action.name = action_name


def theme_nodes_shader():
    """Shader node trees: every node, in a group, a material, a world and a light, animated."""
    clear_scene()
    image()
    group = bpy.data.node_groups.new("AllShader", "ShaderNodeTree")
    all_nodes(group, ("ShaderNode",), "shader")
    # Keys on sockets by index: steps that insert sockets shift these paths.
    for node in list(group.nodes):
        if node.bl_idname == "ShaderNodeBsdfPrincipled" and node.name.endswith(".1"):
            paths = [('nodes["%s"].inputs[%d].default_value' % (node.name, i), -1) for i in range(len(node.inputs))]
            drive_and_key(group, [p for p in paths if attempt("path", group.path_resolve, p[0]) is not None], "Sockets")
    mat = bpy.data.materials.new("Surface")
    mat.use_nodes = True
    nt = mat.node_tree
    for k, idname in enumerate(("ShaderNodeTexImage", "ShaderNodeMixRGB", "ShaderNodeBump", "ShaderNodeTexNoise",
                                "ShaderNodeSeparateRGB", "ShaderNodeMapRange", "ShaderNodeVectorMath")):
        n = attempt(idname, nt.nodes.new, idname)
        if n is not None:
            vary(n, 1)
            n.location = (-300 * k, 200)
    tex = nt.nodes.get("Image Texture")
    if tex:
        tex.image = image()
        pr = [n for n in nt.nodes if n.bl_idname == "ShaderNodeBsdfPrincipled"]
        if pr:
            nt.links.new(tex.outputs[0], pr[0].inputs[0])
            for s in pr[0].inputs:
                if s.name in ("Subsurface", "Specular", "Transmission", "Sheen", "Clearcoat", "Emission Strength"):
                    s.default_value = 0.25
    g = attempt("group node", nt.nodes.new, "ShaderNodeGroup")
    if g:
        g.node_tree = group
    for method in enum_items(bpy.types.Material, "blend_method"):
        m = bpy.data.materials.new("Blend" + method.title())
        attempt("blend_method", setattr, m, "blend_method", method)
        for shadow in enum_items(bpy.types.Material, "shadow_method")[:1]:
            attempt("shadow_method", setattr, m, "shadow_method", shadow)
    for k in range(1, 3):
        m = bpy.data.materials.new("Varied%d" % k)
        m.use_nodes = k == 2
        vary(m, k)
    plain = bpy.data.materials.new("NoNodes")
    plain.use_nodes = False
    plain.diffuse_color = (0.3, 0.6, 0.1, 1.0)
    me = grid_mesh("Plate")
    for m in bpy.data.materials:
        me.materials.append(m)
    new_object("Plate", me)
    for use in (False, True):
        w = bpy.data.worlds.new("World" + ("Nodes" if use else "Plain"))
        w.use_nodes = use
        w.color = (0.1, 0.2, 0.3)
        for kind in ("POINT", "SUN", "SPOT", "AREA"):
            la = bpy.data.lights.new(kind.title() + ("Nodes" if use else "Plain"), kind)
            la.use_nodes = use
            new_object(la.name, la)
    bpy.context.scene.world = bpy.data.worlds["WorldNodes"]


def theme_nodes_geometry():
    """Geometry node trees: every node, groups with interfaces, the modifier with its inputs."""
    clear_scene()
    if not hasattr(bpy.types, "GeometryNodeTree"):
        raise RuntimeError("this version has no geometry nodes")
    group = bpy.data.node_groups.new("AllGeometry", "GeometryNodeTree")
    all_nodes(group, ("GeometryNode", "FunctionNode", "ShaderNode"), "geometry")
    # A small working tree with named inputs, used by a modifier.
    tree = bpy.data.node_groups.new("Used", "GeometryNodeTree")
    attempt("is_modifier", setattr, tree, "is_modifier", True)
    tree_in, tree_out = tree.nodes.new("NodeGroupInput"), tree.nodes.new("NodeGroupOutput")
    group_socket(tree, "Geometry", "NodeSocketGeometry", "INPUT")
    group_socket(tree, "Geometry", "NodeSocketGeometry", "OUTPUT")
    for kind, typ in SOCKET_SOURCES:
        if typ not in ("GEOMETRY", "SHADER"):
            s = group_socket(tree, "Given " + typ.title(), kind, "INPUT")
            if s is not None:
                for key, value in (("description", "A " + typ.lower()), ("hide_value", typ == "INT"),
                                   ("min_value", -5), ("max_value", 5)):
                    try:
                        setattr(s, key, value)
                    except Exception:  # noqa: BLE001
                        pass
    if hasattr(tree, "interface"):
        panel = attempt("panel", tree.interface.new_panel, "Panel", description="A panel", default_closed=True)
        if panel is not None:
            attempt("panel", tree.interface.new_socket, "In Panel", in_out="INPUT", socket_type="NodeSocketFloat",
                    parent=panel)
    geo = [s for s in tree_in.outputs if s.type == "GEOMETRY"]
    if geo:
        setpos = attempt("SetPosition", tree.nodes.new, "GeometryNodeSetPosition")
        if setpos:
            tree.links.new(geo[0], setpos.inputs[0])
            tree.links.new(setpos.outputs[0], tree_out.inputs[0])
        else:
            tree.links.new(geo[0], tree_out.inputs[0])
    inner = attempt("group", tree.nodes.new, "GeometryNodeGroup")
    if inner:
        inner.node_tree = group
    for k in range(2):
        ob = new_object("Geo%d" % k, grid_mesh("Geo%d" % k))
        md = ob.modifiers.new("GeometryNodes", "NODES")
        # 2.93 crashes evaluating some of the nodes.
        md.show_viewport = version() >= 300
        md.node_group = tree
        if k:
            for key in list(md.keys()):
                v = md[key]
                if isinstance(v, bool):
                    md[key] = not v
                elif isinstance(v, int):
                    md[key] = v + 1
                elif isinstance(v, float):
                    md[key] = v + 0.5
                elif isinstance(v, str) and not v:
                    md[key] = "position"
    # Keys on the modifier's inputs and on sockets.
    keys = [k for k in md.keys() if isinstance(md[k], float)]
    drive_and_key(ob, [('modifiers["GeometryNodes"]["%s"]' % k, -1) for k in keys[:2]], "Inputs")


def theme_nodes_compositor():
    """Compositor and texture node trees, in a scene and in groups."""
    clear_scene()
    scene = bpy.context.scene
    image()
    sc2 = bpy.data.scenes.new("Compositing")
    if hasattr(sc2, "compositing_node_group"):
        tree = bpy.data.node_groups.new("SceneCompositor", "CompositorNodeTree")
        sc2.compositing_node_group = tree
    else:
        sc2.use_nodes = True
        tree = sc2.node_tree
    ids = node_ids(("CompositorNode",))
    prev = None
    for k, idname in enumerate(ids):
        for variant in range(3):
            node = attempt("compositor " + idname, tree.nodes.new, idname)
            if node is None:
                break
            node.name = "%s.%d" % (idname, variant)
            node.location = (200 * (k % 20), -300 * (k // 20) - 4000 * variant)
            if variant:
                vary(node, variant, idname)
                fill_inputs(node, variant)
                if hasattr(node, "image") and variant == 2:
                    attempt("image", setattr, node, "image", image())
            if variant == 2:
                colour_in = [s for s in node.inputs if s.type == "RGBA" and s.enabled]
                if prev is not None and colour_in:
                    attempt("link", tree.links.new, prev, colour_in[0])
                colour_out = [s for s in node.outputs if s.type == "RGBA" and s.enabled]
                if colour_out:
                    prev = colour_out[0]
    for node in tree.nodes:
        if node.bl_idname == "CompositorNodeOutputFile":
            for k in range(2):
                for name in ("file_slots", "layer_slots", "file_output_items"):
                    slots = getattr(node, name, None)
                    if slots is not None:
                        try:
                            slots.new("RGBA", "Slot%d" % k) if name == "file_output_items" else slots.new("Slot%d" % k)
                        except Exception as e:  # noqa: BLE001
                            skip(name, e)
    if prev is not None:
        for node in tree.nodes:
            if node.bl_idname in ("CompositorNodeViewer", "CompositorNodeComposite") and node.name.endswith(".2"):
                attempt("link", tree.links.new, prev, node.inputs[0])
    group = bpy.data.node_groups.new("Group", "CompositorNodeTree")
    group_socket(group, "Image", "NodeSocketColor", "INPUT")
    group_socket(group, "Fac", "NodeSocketFloat", "INPUT")
    group_socket(group, "Image", "NodeSocketColor", "OUTPUT")
    gi, go = group.nodes.new("NodeGroupInput"), group.nodes.new("NodeGroupOutput")
    blur = group.nodes.new("CompositorNodeBlur")
    group.links.new(gi.outputs[0], blur.inputs[0])
    group.links.new(blur.outputs[0], go.inputs[0])
    gn = attempt("group node", tree.nodes.new, "CompositorNodeGroup")
    if gn:
        gn.node_tree = group
    for node in tree.nodes:
        if node.bl_idname == "CompositorNodeBlur" and node.name.endswith(".1"):
            drive_and_key(tree, [('nodes["%s"].inputs[1].default_value' % node.name, -1),
                                 ('nodes["%s"].size_x' % node.name, -1)], "Blur")
    vary(scene.render, 1, keep=("engine", "resolution_x", "resolution_y"))
    if hasattr(bpy.types, "TextureNodeTree"):
        tex = bpy.data.node_groups.new("AllTexture", "TextureNodeTree")
        all_nodes(tex, ("TextureNode",), "texture")
        t = bpy.data.textures.new("Noded", "IMAGE")
        t.use_nodes = True


def key_all(ob, name):
    drive_and_key(ob, [("location", -1), ("rotation_euler", -1)], name)


def theme_rig():
    """Armatures, every constraint on objects and bones, actions, drivers, NLA, vertex groups."""
    clear_scene()
    target = new_object("Target", None)
    arm = bpy.data.armatures.new("Armature")
    rig = new_object("Rig", arm)
    set_active(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    prev = None
    for k in range(6):
        b = arm.edit_bones.new("Bone%d" % k)
        b.head, b.tail = (0.3 * k, 0, k * 0.5), (0.3 * k, 0.1, k * 0.5 + 0.5)
        b.roll = 0.1 * k
        b.parent = prev
        b.use_connect = False
        prev = b
        if k % 2:
            for key, value in (("bbone_segments", 4), ("bbone_curveinx", 0.1), ("bbone_rollin", 0.2),
                               ("use_inherit_rotation", False), ("inherit_scale", "NONE"),
                               ("use_inherit_scale", False), ("bbone_handle_type_start", "ABSOLUTE"),
                               ("bbone_scaleinx", 1.25), ("bbone_scalein", (1.1, 1.2, 1.3)), ("envelope_weight", 0.5)):
                if hasattr(b, key):
                    attempt("bone " + key, setattr, b, key, value)
    bpy.ops.object.mode_set(mode="POSE")
    vary(arm, 1)
    if hasattr(arm, "layers"):
        for k, bone in enumerate(arm.bones):
            bone.layers = [i == k or i == 8 for i in range(32)]
        arm.layers = [i < 3 for i in range(32)]
    if hasattr(arm, "collections"):
        for k in range(3):
            c = arm.collections.new("Coll%d" % k)
            c.is_visible = k != 1
            for bone in list(arm.bones)[k::3]:
                c.assign(bone)
    groups = getattr(rig.pose, "bone_groups", None)
    if groups is not None:
        for k in range(2):
            g = groups.new(name="Group%d" % k)
            g.color_set = "THEME0%d" % (k + 1) if k else "CUSTOM"
            for pb in list(rig.pose.bones)[k::2]:
                pb.bone_group = g
    for k, pb in enumerate(rig.pose.bones):
        pb.rotation_mode = ("QUATERNION", "XYZ", "AXIS_ANGLE")[k % 3]
        pb.location = (0.1 * k, 0, 0)
        pb["prop"] = 0.5 * k
        if hasattr(pb, "color"):
            attempt("bone colour", setattr, pb.color, "palette", "THEME0%d" % (k + 1))
    kinds = enum_items(bpy.types.Constraint, "type")
    holder = new_object("Constrained", None)
    for k, kind in enumerate(kinds):
        for n, owner in ((0, holder), (1, rig.pose.bones[k % 6])):
            try:
                con = owner.constraints.new(kind)
            except Exception as e:  # noqa: BLE001
                skip("constraint " + kind, e)
                continue
            vary(con, n)
            con.name = "%s%d" % (kind.title(), n)
            if hasattr(con, "target"):
                attempt(kind, setattr, con, "target", target if n == 0 else rig)
                if n and hasattr(con, "subtarget"):
                    con.subtarget = "Bone0"
            if hasattr(con, "targets"):
                t = attempt(kind, con.targets.new)
                if t:
                    t.target, t.subtarget = rig, "Bone1"
            if n == 0 and kind in ("CHILD_OF", "OBJECT_SOLVER", "PIVOT"):
                con.influence = 0.5
    bpy.ops.object.mode_set(mode="OBJECT")
    for k in range(2):
        ob = new_object("Cube%d" % k, grid_mesh("Skin%d" % k))
        for b in arm.bones:
            vg = ob.vertex_groups.new(name=b.name)
            vg.add([k, k + 1, k + 2], 0.5 + 0.1 * k, "REPLACE")
        md = ob.modifiers.new("Armature", "ARMATURE")
        md.object = rig
        if k:
            vary(md, 1)
        ob.parent = rig
        if k:
            ob.parent_type, ob.parent_bone = "BONE", "Bone2"
        key_all(ob, "CubeAction%d" % k)
    # An action with groups, modifiers, all kinds of interpolation, and drivers.
    for pb in rig.pose.bones:
        path = {"QUATERNION": "rotation_quaternion", "AXIS_ANGLE": "rotation_axis_angle"}.get(pb.rotation_mode, "rotation_euler")
        for frame in (1, 5, 10):
            pb.keyframe_insert(path, frame=frame, group=pb.name)
            pb.keyframe_insert("location", frame=frame)
            pb.keyframe_insert('["prop"]', frame=frame)
    act = rig.animation_data.action
    act.name = "RigAction"
    curves = action_curves(act)
    interp = enum_items(bpy.types.Keyframe, "interpolation")
    easing = enum_items(bpy.types.Keyframe, "easing")
    kinds = enum_items(bpy.types.FModifier, "type")
    for k, fc in enumerate(curves):
        for j, kp in enumerate(fc.keyframe_points):
            kp.interpolation = interp[(k + j) % len(interp)]
            kp.easing = easing[(k + j) % len(easing)]
        if k < 2 * len(kinds) and kinds[k % len(kinds)] != "NULL":
            md = attempt("fmodifier", fc.modifiers.new, kinds[k % len(kinds)])
            if md and k >= len(kinds):
                vary(md, 1)
        fc.extrapolation = ("CONSTANT", "LINEAR")[k % 2]
        attempt("auto_smoothing", setattr, fc, "auto_smoothing", ("NONE", "CONT_ACCEL")[k % 2])
    attempt("pose_markers", act.pose_markers.new, "Pose")
    attempt("frame range", setattr, act, "use_frame_range", True)
    drv = target.driver_add("location", 0).driver
    drv.type = "SCRIPTED"
    drv.expression = "var + 1"
    for kind in enum_items(bpy.types.DriverVariable, "type"):
        v = attempt("driver variable", drv.variables.new)
        if v:
            attempt("driver variable", setattr, v, "type", kind)
            for t in v.targets:
                attempt("driver target", setattr, t, "id", rig)
                attempt("driver target", setattr, t, "bone_target", "Bone1")
                if kind == "SINGLE_PROP":
                    t.data_path = 'pose.bones["Bone1"]["prop"]'
    ad = holder
    key_all(ad, "HolderAction")
    tr = ad.animation_data.nla_tracks.new()
    tr.name = "Track"
    strip = attempt("nla strip", tr.strips.new, "Strip", 1, act if holder is None else bpy.data.actions["CubeAction0"])
    if strip:
        strip.use_auto_blend = True
        strip.scale = 2.0
        strip.blend_type = "ADD"
    for a in list(bpy.data.actions)[:1]:
        a.use_fake_user = True
    if hasattr(bpy.types.Action, "slots") and version() >= 404:
        a = bpy.data.actions.new("Layered")
        s = attempt("slot", lambda: a.slots.new("OBJECT", "Cube"))
        if s:
            lay = a.layers.new("Layer")
            st = lay.strips.new(type="KEYFRAME")
            bag = st.channelbag(s, ensure=True)
            fc = bag.fcurves.new("location", index=1)
            fc.keyframe_points.insert(1, 2.0)


def action_curves(act):
    if hasattr(act, "fcurves"):
        return list(act.fcurves)
    out = []
    for lay in act.layers:
        for st in lay.strips:
            for bag in st.channelbags:
                out += list(bag.fcurves)
    return out


def theme_strips():
    """The video sequencer: every effect strip, scene, colour, text, adjustment, meta, modifiers."""
    clear_scene()
    scene = bpy.context.scene
    scene.sequence_editor_create()
    ed = scene.sequence_editor
    strips = ed.strips if hasattr(ed, "strips") else ed.sequences
    set_context_frame(1, 200)
    im_path = "//missing.png"
    other = bpy.data.scenes.new("Other")
    made = []

    def effect(name, kind, channel, start, end, a=None, b=None):
        kw = {"name": name, "type": kind, "channel": channel, "frame_start": start}
        if version() >= 500:
            kw["length"] = end - start
            if a is not None:
                kw["input1"] = a
            if b is not None:
                kw["input2"] = b
        else:
            kw["frame_end"] = end
            if a is not None:
                kw["seq1"] = a
            if b is not None:
                kw["seq2"] = b
        return strips.new_effect(**kw)

    a = effect("ColorA", "COLOR", 1, 1, 50)
    b = effect("ColorB", "COLOR", 2, 20, 80)
    made += [a, b]
    if hasattr(bpy.context.workspace, "sequencer_scene"):
        bpy.context.workspace.sequencer_scene = scene
    # Every strip modifier, on both.
    for s in made:
        for kind in enum_items(getattr(bpy.types, "StripModifier", None) or bpy.types.SequenceModifier, "type"):
            md = attempt("strip modifier", s.modifiers.new, kind.title(), kind)
            if md and s == b:
                vary(md, 1)
    channel = 3
    struct = bpy.types.Strip if hasattr(bpy.types, "Strip") and version() >= 404 else bpy.types.Sequence
    kinds = enum_items(struct, "type")
    for kind in kinds:
        if kind in ("IMAGE", "META", "SCENE", "MOVIE", "MOVIECLIP", "MASK", "SOUND", "COLOR"):
            continue
        two = kind in ("CROSS", "ADD", "SUBTRACT", "ALPHA_OVER", "ALPHA_UNDER", "GAMMA_CROSS", "MULTIPLY", "OVER_DROP",
                       "WIPE", "COLORMIX", "COMPOSITOR")
        one = kind in ("GLOW", "TRANSFORM", "SPEED", "GAUSSIAN_BLUR")
        for variant in range(2):
            try:
                s = effect("%s%d" % (kind, variant), kind, channel % 30 + 1, 20, 50, a if (one or two) else None, b if two else None)
            except Exception as e:  # noqa: BLE001
                skip("strip " + kind, e)
                break
            channel += 1
            if variant:
                vary(s, 1, keep=("frame_offset_start", "frame_offset_end", "animation_offset_start", "animation_offset_end",
                                 "frame_still_start", "frame_still_end"))
            made.append(s)
    img = attempt("image strip", strips.new_image, name="Image", filepath=im_path, channel=1, frame_start=100)
    if img:
        for k in range(4):
            attempt("image elements", img.elements.append, "missing%d.png" % k)
        attempt("offset", setattr, img, "frame_offset_start", 1)
        attempt("offset", setattr, img, "frame_offset_end", 1)
        made.append(img)
    sc = attempt("scene strip", strips.new_scene, name="Scene", scene=other, channel=2, frame_start=100)
    if sc:
        made.append(sc)
    mask = bpy.data.masks.new("Mask")
    # 2.80 crashes saving a mask strip made by a script.
    ms = version() > 280 and attempt("mask strip", strips.new_mask, name="Mask", mask=mask, channel=3, frame_start=100)
    if ms:
        made.append(ms)
    meta = attempt("meta strip", lambda: strips.new_meta(name="Meta", channel=4, frame_start=100))
    if meta:
        inner = meta.strips if hasattr(meta, "strips") else meta.sequences
        kw = {"name": "Inner", "type": "COLOR", "channel": 1, "frame_start": 100}
        kw["length" if version() >= 500 else "frame_end"] = 30 if version() >= 500 else 130
        attempt("inner strip", inner.new_effect, **kw)
        made.append(meta)
    # Transforms, crops, keys.
    for k, s in enumerate(made):
        if hasattr(s, "transform") and s.transform:
            s.transform.offset_x = 10 + k
            if hasattr(s.transform, "scale_x"):
                s.transform.scale_x = 1.5
                s.transform.rotation = 0.25
        if hasattr(s, "crop") and s.crop:
            s.crop.min_x = 5
        attempt("speed", setattr, s, "speed_factor", 1.5 if k % 2 else 1.0)
        attempt("blend", setattr, s, "blend_alpha", 0.5)
        s.keyframe_insert("blend_alpha", frame=1)
        s.keyframe_insert("blend_alpha", frame=30)
        s.mute = k % 5 == 0
        s.lock = k % 7 == 0
    if hasattr(a, "transform") and a.transform:
        attempt("key", a.transform.keyframe_insert, "offset_x", frame=10)
    for k in range(3):
        m = scene.timeline_markers.new("M%d" % k, frame=10 * k)
        m.select = bool(k % 2)
    if hasattr(ed, "channels"):
        ed.channels[1].name = "Named"
        ed.channels[2].mute = True
    vary(ed, 1)
    ts = scene.tool_settings
    if getattr(ts, "sequencer_tool_settings", None):
        vary(ts.sequencer_tool_settings, 1)


def gpencil_legacy(name, variant):
    """A grease pencil object of the kind before 4.3."""
    pencils = getattr(bpy.data, "grease_pencils")
    gp = pencils.new(name)
    ob = new_object(name, gp)
    for m in range(2):
        mat = bpy.data.materials.new("%sMat%d" % (name, m))
        bpy.data.materials.create_gpencil_data(mat)
        st = mat.grease_pencil
        st.color = (0.1 + 0.4 * m, 0.2, 0.3, 0.9)
        st.fill_color = (0.7, 0.5 * m, 0.2, 0.8)
        if m:
            vary(st, variant)
            st.show_fill = True
        gp.materials.append(mat)
    for lay in range(3):
        gl = gp.layers.new("Layer%d" % lay, set_active=True)
        gl.opacity = 1.0 - 0.2 * lay
        attempt("tint", setattr, gl, "tint_color", (0.5, 0.2, 0.1))
        attempt("tint", setattr, gl, "tint_factor", 0.25 * lay)
        attempt("line change", setattr, gl, "line_change", lay)
        attempt("blend", setattr, gl, "blend_mode", enum_items(type(gl), "blend_mode")[lay % 3])
        attempt("parent", setattr, gl, "pass_index", lay)
        if lay == 2:
            gl.hide, gl.lock = True, True
            attempt("layer transform", setattr, gl, "location", (0.1, 0.2, 0.3))
            attempt("layer transform", setattr, gl, "rotation", (0.1, 0.2, 0.3))
            attempt("mask", lambda: setattr(gl, "use_mask_layer", True))
            attempt("mask", lambda: gl.mask_layers.add(gp.layers[0]))
        for frame in (1, 10):
            fr = gl.frames.new(frame)
            for s in range(3):
                st = fr.strokes.new()
                st.line_width = 20 + 10 * s
                attempt("display_mode", setattr, st, "display_mode", "3DSPACE")
                st.material_index = s % 2
                st.points.add(5)
                for p in range(5):
                    st.points[p].co = (0.2 * p, 0.1 * s, 0.05 * p * p)
                    st.points[p].pressure = 0.5 + 0.1 * p
                    st.points[p].strength = 1.0 - 0.1 * p
                    attempt("vertex colour", lambda q=st.points[p]: setattr(q, "vertex_color", (0.2, 0.4, 0.6, 0.5)))
                    attempt("uv", lambda q=st.points[p]: setattr(q, "uv_rotation", 0.1))
                attempt("cyclic", setattr, st, "use_cyclic" if hasattr(st, "use_cyclic") else "draw_cyclic", s == 1)
                attempt("caps", setattr, st, "start_cap_mode", "FLAT" if s else "ROUND")
                attempt("hardness", setattr, st, "hardness", 0.5 + 0.1 * s)
                if s == 2 and hasattr(gp, "curve_edit_threshold"):
                    attempt("stroke fill colour", setattr, st, "vertex_color_fill", (0.3, 0.1, 0.2, 0.5))
    vary(gp, variant)
    vg = ob.vertex_groups.new(name="Weights")
    attempt("weights", lambda: gp.layers[0].frames[0].strokes[0].points.weight_set(vertex_group_index=0, point_index=1, weight=0.5))
    return ob, vg


def gpencil_new(name, variant):
    """A grease pencil object of the kind from 4.3 on."""
    gp = getattr(bpy.data, "grease_pencils_v3", bpy.data.grease_pencils).new(name)
    ob = new_object(name, gp)
    for m in range(2):
        mat = bpy.data.materials.new("%sMat%d" % (name, m))
        bpy.data.materials.create_gpencil_data(mat)
        st = mat.grease_pencil
        st.color = (0.1 + 0.4 * m, 0.2, 0.3, 0.9)
        if m:
            vary(st, variant)
            st.show_fill = True
        gp.materials.append(mat)
    grp = attempt("layer group", gp.layer_groups.new, "Group")
    for lay in range(3):
        gl = gp.layers.new("Layer%d" % lay, set_active=True)
        vary(gl, variant, keep=("parent_bone", "lock"))
        if lay == 2:
            attempt("layer group", lambda: gp.layers.move_to_layer_group(gl, grp))
            attempt("mask", lambda: gl.mask_layers.add(gp.layers[0]))
        for frame in (1, 10):
            dr = gl.frames.new(frame).drawing
            dr.add_strokes([4, 5, 6])
            for s, stroke in enumerate(dr.strokes):
                stroke.material_index = s % 2
                stroke.cyclic = s == 1
                attempt("softness", setattr, stroke, "softness", 0.1 * s)
                for p, pt in enumerate(stroke.points):
                    pt.position = (0.2 * p, 0.1 * s, 0.05 * p * p)
                    pt.radius = 0.01 + 0.005 * p
                    pt.opacity = 1.0 - 0.1 * p
                    pt.vertex_color = (0.2, 0.4, 0.6, 0.5)
            attempt("curve type", lambda: dr.set_types(type="BEZIER", indices=(2,)))
    vg = ob.vertex_groups.new(name="Weights")
    return ob, vg


def theme_gpencil():
    """Grease pencil: drawings old and new, materials, effects, modifiers, layers, masks."""
    clear_scene()
    new = version() >= 403
    make = gpencil_new if new else gpencil_legacy
    bpy.context.scene.frame_set(1)
    for variant in range(1, 3):
        ob, _ = make("Pencil%d" % variant, variant)
        mods = ob.modifiers if new else ob.grease_pencil_modifiers
        kinds = enum_items(bpy.types.Modifier if new else bpy.types.GpencilModifier, "type")
        for kind in kinds:
            if new and not kind.startswith("GREASE_PENCIL"):
                continue
            md = attempt("gp modifier " + kind, mods.new, kind.title(), kind)
            if md and variant == 2:
                vary(md, 1)
            if md is not None and kind.endswith(("BUILD", "TIME")):
                md.show_viewport = False
        for kind in enum_items(bpy.types.ShaderFx, "type"):
            fx = attempt("effect " + kind, ob.shader_effects.new, kind.title(), kind)
            if fx and variant == 2:
                vary(fx, 1)
        key_all(ob, "PencilAction%d" % variant)
    if not new:
        gp = bpy.data.grease_pencils["Pencil1"]
        drive_and_key(gp, [('layers["Layer0"].opacity', -1), ('layers["Layer1"].tint_factor', -1)], "GpLayers")
        # Annotations on the scene.
        note = bpy.data.grease_pencils.new("Notes")
        lay = note.layers.new("Note", set_active=True)
        st = lay.frames.new(1).strokes.new()
        st.points.add(3)
        attempt("annotation", setattr, bpy.context.scene, "grease_pencil", note)
    else:
        note = attempt("annotation", lambda: getattr(bpy.data, "annotations", bpy.data.grease_pencils).new("Notes"))
        if note:
            note.layers.new("Note", set_active=True).frames.new(1)
            for key in ("annotation", "grease_pencil"):
                if hasattr(bpy.context.scene, key):
                    attempt("annotation", setattr, bpy.context.scene, key, note)
    sc = bpy.context.scene
    if hasattr(sc, "grease_pencil_settings"):
        vary(sc.grease_pencil_settings, 1)
    vary(bpy.context.tool_settings, 1, keep=("sculpt", "lock_object_mode"))


def theme_curves():
    """Curves, surfaces, text, metaballs, lattices, hair curves, point clouds, volumes."""
    clear_scene()
    for k, kind in enumerate(("BEZIER", "POLY", "NURBS")):
        for variant in range(2):
            cu = bpy.data.curves.new("%s%d" % (kind.title(), variant), "CURVE")
            sp = cu.splines.new(kind)
            pts = sp.bezier_points if kind == "BEZIER" else sp.points
            pts.add(4)
            for i, p in enumerate(pts):
                co = (i * 0.5, 0.25 * (i % 2), 0.1 * i)
                p.co = co if kind == "BEZIER" else co + (1.0,)
                p.radius, p.tilt = 1.0 + 0.1 * i, 0.1 * i
                attempt("weight", setattr, p, "weight_softbody", 0.5)
            if kind == "BEZIER":
                for p in pts:
                    p.handle_left_type = p.handle_right_type = "AUTO"
            sp.use_cyclic_u = bool(variant)
            if variant:
                vary(cu, 1, keep=("eval_time",))
                vary(sp, 1)
            cu.materials.append(bpy.data.materials.new("CurveMat%d%d" % (k, variant)))
            ob = new_object(cu.name, cu)
            drive_and_key(cu, [("eval_time", -1), ("bevel_depth", -1)], "CurveAction%d%d" % (k, variant))
            ob.shape_key_add(name="Basis")
            sk = ob.shape_key_add(name="Key1")
            sk.value = 0.5
    surf = bpy.data.curves.new("Surface", "SURFACE")
    new_object("Surface", surf)
    for variant in range(2):
        txt = bpy.data.curves.new("Text%d" % variant, "FONT")
        txt.body = "Blend\nfile %d" % variant
        if variant:
            vary(txt, 1, keep=("body", "body_format"))
            for i, c in enumerate(txt.body_format):
                c.use_bold = i % 2 == 0
                attempt("kerning", setattr, c, "kerning", 0.1)
        new_object(txt.name, txt)
        mb = bpy.data.metaballs.new("Meta%d" % variant)
        for kind in enum_items(bpy.types.MetaElement, "type"):
            el = mb.elements.new(type=kind)
            el.co = (variant, 0, 0)
        if variant:
            vary(mb, 1)
        new_object(mb.name, mb)
        lt = bpy.data.lattices.new("Lattice%d" % variant)
        lt.points_u, lt.points_v, lt.points_w = 3, 2, 2
        if variant:
            vary(lt, 1)
        lo = new_object(lt.name, lt)
        lo.shape_key_add(name="Basis")
    if hasattr(bpy.data, "hair_curves"):
        plate = new_object("Scalp", grid_mesh("Scalp"))
        hc = attempt("hair curves", bpy.data.hair_curves.new, "Hair")
        if hc is not None:
            attempt("hair curves", lambda: hc.add_curves([4, 3, 5]))
            for p in getattr(hc, "points", []):
                p.position = (0.1 * p.index, 0.2, 0.1 * (p.index % 4))
            attempt("surface", setattr, hc, "surface", plate)
            attempt("surface", setattr, hc, "surface_uv_map", "UVMap")
            for name, kind, domain in (("radius", "FLOAT", "POINT"), ("extra", "FLOAT_COLOR", "CURVE")):
                attempt("hair attribute", hc.attributes.new, name, kind, domain)
            new_object("Hair", hc)
    if hasattr(bpy.data, "pointclouds"):
        pc = attempt("point cloud", bpy.data.pointclouds.new, "Points")
        if pc is not None:
            new_object("Points", pc)
    if hasattr(bpy.data, "volumes"):
        vol = bpy.data.volumes.new("Volume")
        vary(vol, 1)
        new_object("Volume", vol)
    for prop in ("TEXTURE", "EMPTY"):
        pass
    empty = new_object("Empty", None)
    attempt("empty", setattr, empty, "empty_display_type", "ARROWS")
    for kind in enum_items(bpy.types.LightProbe, "type"):
        lp = attempt("light probe", bpy.data.lightprobes.new, kind.title(), kind) if version() >= 281 else None
        if lp:
            vary(lp, 1)
            new_object(lp.name, lp)
    sp = bpy.data.speakers.new("Speaker")
    new_object("Speaker", sp)


def theme_particles():
    """Particle systems, hair, physics (cloth, soft body, fluid, rigid body), force fields."""
    clear_scene()
    coll = bpy.data.collections.new("Instances")
    for k, kind in enumerate(("EMITTER", "HAIR")):
        for variant in range(2):
            name = "%s%d" % (kind.title(), variant)
            ob = new_object(name, grid_mesh(name))
            ob.modifiers.new(name, "PARTICLE_SYSTEM")
            ps = ob.particle_systems[0]
            st = ps.settings
            st.type = kind
            st.count = 8
            if variant:
                vary(st, 1, keep=("type", "count", "child_nbr", "rendered_child_count", "child_percent", "hair_step",
                                  "display_step", "render_step", "draw_step"))
                st.render_type = "COLLECTION"
                attempt("instance collection", setattr, st, "instance_collection", coll)
                tex = bpy.data.textures.new("PartTex", "CLOUDS")
                slot = st.texture_slots.add()
                slot.texture = tex
                vary(slot, 1)
            vary(ps, variant)
    holder = new_object("Physics", grid_mesh("Physics"))
    for kind in ("CLOTH", "COLLISION", "SOFT_BODY", "DYNAMIC_PAINT", "FLUID", "FLUID_SIMULATION", "SMOKE", "EXPLODE", "OCEAN"):
        md = attempt("physics " + kind, holder.modifiers.new, kind.title(), kind)
        if md is None:
            continue
        for sub in ("settings", "collision_settings", "effector_weights"):
            s = getattr(md, sub, None)
            if s is not None:
                vary(s, 1)
        if kind == "FLUID" and hasattr(md, "fluid_type"):
            md.fluid_type = "DOMAIN"
            vary(md.domain_settings, 1, keep=("resolution_max", "cache_directory", "cache_type"))
        if kind == "SMOKE":
            md.smoke_type = "DOMAIN"
        if kind == "FLUID_SIMULATION":
            md.settings.type = "DOMAIN"
    flow = new_object("Flow", grid_mesh("Flow"))
    md = attempt("flow", flow.modifiers.new, "Fluid", "FLUID" if version() >= 282 else "SMOKE")
    if md:
        attempt("flow", setattr, md, "fluid_type" if hasattr(md, "fluid_type") else "smoke_type", "FLOW")
    for kind in enum_items(bpy.types.FieldSettings, "type"):
        ob = new_object("Field" + kind.title(), None)
        set_active(ob)
        if ob.field is None:
            attempt("force field", bpy.ops.object.forcefield_toggle)
        if ob.field:
            attempt("force field", setattr, ob.field, "type", kind)
            vary(ob.field, 1, keep=("type",))
    for k in range(3):
        ob = new_object("Rigid%d" % k, grid_mesh("Rigid%d" % k))
        set_active(ob)
        attempt("rigid body", bpy.ops.rigidbody.object_add)
        if ob.rigid_body:
            vary(ob.rigid_body, k)
    for kind in enum_items(bpy.types.RigidBodyConstraint, "type"):
        ob = new_object("Join" + kind.title(), None)
        set_active(ob)
        attempt("rigid body constraint", bpy.ops.rigidbody.constraint_add, type=kind)
        if ob.rigid_body_constraint:
            ob.rigid_body_constraint.object1 = bpy.data.objects["Rigid0"]
            vary(ob.rigid_body_constraint, 1, keep=("type",))
    for k, kind in enumerate(enum_items(bpy.types.Texture, "type")):
        tx = attempt("texture", bpy.data.textures.new, "Tex" + kind.title(), kind)
        if tx:
            vary(tx, 1, keep=("image_user", "use_nodes"))


def theme_modifiers():
    """Every object modifier, as created and with other settings, on meshes with what they use."""
    clear_scene()
    helper = new_object("Helper", grid_mesh("Helper"))
    curve = bpy.data.curves.new("Path", "CURVE")
    curve.splines.new("BEZIER").bezier_points.add(2)
    path = new_object("Path", curve)
    lattice = new_object("Lattice", bpy.data.lattices.new("Lattice"))
    tex = bpy.data.textures.new("Tex", "CLOUDS")
    kinds = enum_items(bpy.types.Modifier, "type")
    for variant in range(3):
        ob = None
        for k, kind in enumerate(kinds):
            if kind.startswith("GREASE_PENCIL") or kind in ("PARTICLE_SYSTEM", "PARTICLE_INSTANCE", "NODES", "CLOTH", "COLLISION",
                                                            "SOFT_BODY", "FLUID", "FLUID_SIMULATION", "SMOKE",
                                                            "DYNAMIC_PAINT", "SURFACE", "VOLUME_DISPLACE", "MESH_TO_VOLUME"):
                if not (kind in ("VOLUME_DISPLACE", "MESH_TO_VOLUME") and version() >= 290):
                    continue
            if ob is None or k % 10 == 0:
                ob = new_object("Mod%d_%d" % (variant, k // 10), grid_mesh("Mod%d_%d" % (variant, k // 10)))
                vg = ob.vertex_groups.new(name="Group")
                vg.add([0, 1, 2], 0.5, "REPLACE")
            md = attempt("modifier " + kind, ob.modifiers.new, kind.title(), kind)
            if md is None:
                continue
            md.show_viewport = False
            if variant:
                vary(md, variant)
            for key, value in (("object", helper), ("target", helper), ("vertex_group", "Group"), ("texture", tex),
                               ("offset_object", helper), ("mirror_object", helper), ("auxiliary_target", helper)):
                if variant and hasattr(md, key):
                    use = {"CURVE": path, "LATTICE": lattice}.get(kind, value) if key == "object" else value
                    try:
                        setattr(md, key, use)
                    except Exception:  # noqa: BLE001
                        pass
            if kind == "WARP" and variant:
                attempt("warp", setattr, md, "object_from", helper)
            curvemap = getattr(md, "falloff_curve", None) or getattr(md, "map_curve", None) or getattr(md, "custom_profile", None)
            if curvemap is not None and variant:
                attempt("curve", lambda: curvemap.curves[0].points.new(0.5, 0.8))
            attempt("key", ob.keyframe_insert, 'modifiers["%s"].show_render' % md.name, frame=1) if k % 7 == 0 else None
    # Smooth shading by angle: a mesh setting before 4.1.
    for k, (auto, angle) in enumerate(((True, 0.5), (True, 3.14159), (False, 0.5))):
        me = grid_mesh("Smooth%d" % k)
        for p in me.polygons:
            p.use_smooth = p.index % 3 != 0
        attempt("auto smooth", setattr, me, "use_auto_smooth", auto)
        attempt("auto smooth", setattr, me, "auto_smooth_angle", angle)
        for e in me.edges:
            attempt("sharp", setattr, e, "use_edge_sharp", e.index % 5 == 0) if e.index < 12 else None
            attempt("seam", setattr, e, "use_seam", e.index % 4 == 0) if e.index < 12 else None
            attempt("freestyle", setattr, e, "use_freestyle_mark", e.index % 6 == 0) if e.index < 12 else None
        for layer, kind in (("bevel_weight", "bevel"), ("crease", "crease")):
            try:
                for e in me.edges:
                    setattr(e, layer, 0.1 * (e.index % 10))
            except AttributeError:
                attempt(kind, lambda n=kind + "_weight_edge": me.attributes.new(n, "FLOAT", "EDGE"))
        if k == 0:
            attempt("custom normals", lambda: me.normals_split_custom_set([(0.0, 0.6, 0.8)] * len(me.loops)))
        ob = new_object("Smooth%d" % k, me)
        if k == 1:
            ob.modifiers.new("Subdivision", "SUBSURF").levels = 1
            md = ob.modifiers.new("WeightedNormal", "WEIGHTED_NORMAL")
            attempt("weighted normal", setattr, md, "keep_sharp", True)
        if hasattr(ob, "face_maps"):
            fm = ob.face_maps.new(name="FaceMap")
            fm.add([0, 2, 4])
    col = attempt("vertex colours", lambda: me.vertex_colors.new(name="Col"))
    if col:
        for d in col.data:
            d.color = (0.25, 0.5, 0.75, 1.0)
    if hasattr(me, "attributes"):
        for name, kind, domain in (("f", "FLOAT", "POINT"), ("i", "INT", "EDGE"), ("v", "FLOAT_VECTOR", "POINT"),
                                   ("b", "BOOLEAN", "FACE"), ("c", "FLOAT_COLOR", "POINT"), ("bc", "BYTE_COLOR", "CORNER"),
                                   ("v2", "FLOAT2", "CORNER"), ("i8", "INT8", "POINT"), ("q", "QUATERNION", "POINT")):
            attempt("attribute " + kind, me.attributes.new, name, kind, domain)


def brush_curve(br):
    return br.curve_distance_falloff if hasattr(br, "curve_distance_falloff") else br.curve


def theme_paint():
    """Brushes of every mode and tool, palettes, paint curves, the tool settings of all modes."""
    clear_scene()
    scene = bpy.context.scene
    ts = scene.tool_settings
    me = grid_mesh("Painted")
    ob = new_object("Painted", me)
    set_active(ob)
    for mode in ("SCULPT", "VERTEX_PAINT", "WEIGHT_PAINT", "TEXTURE_PAINT", "OBJECT"):
        attempt("mode " + mode, bpy.ops.object.mode_set, mode=mode)
    curve = bpy.data.paint_curves.new("Curve") if hasattr(bpy.data.paint_curves, "new") else None
    pal = bpy.data.palettes.new("Palette")
    for k in range(4):
        c = pal.colors.new()
        c.color = (0.25 * k, 0.5, 1.0 - 0.25 * k)
        c.weight = 0.1 * k
    tools = [p.identifier for p in bpy.types.Brush.bl_rna.properties if p.identifier.endswith(("_tool", "_brush_type"))]
    modes = ["SCULPT", "VERTEX_PAINT", "WEIGHT_PAINT", "TEXTURE_PAINT", "SCULPT_CURVES", "PAINT_GPENCIL", "SCULPT_GPENCIL", "VERTEX_GPENCIL", "WEIGHT_GPENCIL",
             "PAINT_GREASE_PENCIL", "SCULPT_GREASE_PENCIL", "VERTEX_GREASE_PENCIL", "WEIGHT_GREASE_PENCIL"]
    tex = bpy.data.textures.new("BrushTex", "CLOUDS")
    for mode in modes:
        for variant in range(2):
            br = attempt("brush " + mode, bpy.data.brushes.new, "%s%d" % (mode.title(), variant), mode=mode)
            if br is None:
                break
            if "GPENCIL" in mode or "GREASE" in mode:
                attempt("gpencil brush", bpy.data.brushes.create_gpencil_data, br)
            if variant:
                vary(br, 1, keep=("size",))
                br.size = 77
                if hasattr(br, "use_frontface_falloff"):
                    br.use_frontface_falloff = True
                    br.falloff_angle = 0.5
                br.texture = tex
                vary(br.texture_slot, 1)
                if getattr(br, "gpencil_settings", None):
                    vary(br.gpencil_settings, 1)
                attempt("curve", lambda: brush_curve(br).curves[0].points.new(0.5, 0.75))
                attempt("gradient", setattr, br, "use_gradient", True)
                attempt("paint curve", setattr, br, "paint_curve", curve)
    for tool in tools:
        for item in enum_items(bpy.types.Brush, tool):
            mode = {"sculpt": "SCULPT", "vertex": "VERTEX_PAINT", "weight": "WEIGHT_PAINT", "image": "TEXTURE_PAINT",
                    "curves": "SCULPT_CURVES"}.get(tool.split("_")[0])
            if mode is None:
                continue
            br = attempt("brush", bpy.data.brushes.new, "%s %s" % (tool.split("_")[0].title(), item.title()), mode=mode)
            if br:
                attempt("tool " + item, setattr, br, tool, item)
                if item in ("SCRAPE", "FILL", "FLATTEN"):
                    for key, value in (("use_plane_trim", True), ("plane_trim", 0.4), ("use_original_normal", True),
                                       ("plane_offset", 0.2), ("invert_to_scrape_fill", True), ("sharp_threshold", 0.1)):
                        if hasattr(br, key):
                            attempt("plane", setattr, br, key, value)
    for name in ("sculpt", "vertex_paint", "weight_paint", "image_paint", "gpencil_paint", "gpencil_sculpt_paint",
                 "gpencil_vertex_paint", "gpencil_weight_paint", "curves_sculpt", "gpencil_sculpt", "uv_sculpt"):
        p = getattr(ts, name, None)
        # 4.2 crashes saving a file whose UV sculpt settings were touched.
        if p is None or (name == "uv_sculpt" and version() < 405):
            skip("paint settings", name)
            continue
        vary(p, 1, keep=("palette", "brush"))
        attempt("palette", setattr, p, "palette", pal)
    ups = getattr(ts, "unified_paint_settings", None)
    if ups is not None:
        vary(ups, 1)
        ups.size = 33
    attempt("sculpt symmetry", setattr, me, "use_mirror_x", True)
    mask = attempt("mask", lambda: me.vertex_paint_masks.new()) if hasattr(me, "vertex_paint_masks") else None
    if mask:
        mask.data[0].value = 0.5
    attempt("mesh mask", lambda: me.attributes.new(".sculpt_mask", "FLOAT", "POINT"))
    attempt("face sets", lambda: me.attributes.new(".sculpt_face_set", "INT", "FACE"))


def theme_shapekeys():
    """Shape keys (relative and absolute) with drivers and keys; custom properties of every kind."""
    clear_scene()
    for variant in range(2):
        ob = new_object("Keys%d" % variant, grid_mesh("Keys%d" % variant))
        ob.shape_key_add(name="Basis")
        for k in range(3):
            sk = ob.shape_key_add(name="Key%d" % k)
            sk.value, sk.slider_min, sk.slider_max = 0.25 * k, -1.0, 2.0
            sk.mute = k == 1
            sk.data[k].co.z += 0.5
            sk.interpolation = ("KEY_LINEAR", "KEY_CARDINAL", "KEY_BSPLINE")[k]
        keys = ob.data.shape_keys
        keys.use_relative = not variant
        keys.eval_time = 10.0
        ob.active_shape_key_index = 2
        attempt("lock", setattr, sk, "lock_shape", True)
        drive_and_key(keys, [('key_blocks["Key0"].value', -1), ("eval_time", -1)], "ShapeAction%d" % variant)
        fc = keys.driver_add('key_blocks["Key1"].value')
        fc.driver.expression = "0.5"
        ob["int"], ob["float"], ob["text"], ob["array"] = 3, 0.5, "words", [1.0, 2.0, 3.0]
        ob["group"] = {"a": 1, "b": [1, 2], "c": {"d": "e"}}
        ob["bool"] = True
        if hasattr(ob, "id_properties_ui"):
            ob.id_properties_ui("float").update(min=0.0, max=2.0, soft_max=1.5, description="A number", default=0.25)
            ob.id_properties_ui("int").update(min=-3, max=9, step=2)
        else:
            from rna_prop_ui import rna_idprop_ui_prop_get
            for key in ("float", "int"):
                ui = rna_idprop_ui_prop_get(ob, key)
                ui.update({"min": 0.0 if key == "float" else -3, "max": 2.0 if key == "float" else 9,
                           "description": "A number", "default": 0.25 if key == "float" else 1})
        ob.color = (0.1, 0.2, 0.3, 0.4)
        ob.pass_index = 3
        for key in ("visible_camera", "visible_shadow", "is_holdout"):
            attempt("visibility", setattr, ob, key, key == "is_holdout") if hasattr(ob, key) else None
    ob = new_object("Object0", grid_mesh("Object0"))
    ob.instance_type = "VERTS"
    vary(ob, 1, keep=("instance_type", "parent_type", "active_material_index", "active_shape_key_index", "mode"))


def theme_linked(out_dir=None, tag=None):
    """Data linked from a library file, proxies or overrides, indirectly linked data."""
    clear_scene()
    lib = os.path.join(out_dir, tag + "_linked_lib.blend")
    coll = bpy.data.collections.new("LibColl")
    ob = bpy.data.objects.new("LibCube", grid_mesh("LibMesh"))
    mat = bpy.data.materials.new("LibMat")
    mat.use_nodes = True
    ob.data.materials.append(mat)
    ob.modifiers.new("Array", "ARRAY")
    child = bpy.data.objects.new("LibChild", ob.data)
    child.parent = ob
    coll.objects.link(ob)
    coll.objects.link(child)
    act = attempt("action", lambda: (ob.keyframe_insert("location", frame=1), ob.animation_data.action)[1])
    if act:
        act.name = "LibAction"
    data = {coll, bpy.data.objects["LibCube"]}
    bpy.data.libraries.write(lib, data, path_remap="RELATIVE_ALL", compress=True) if version() >= 290 else \
        bpy.data.libraries.write(lib, data, relative_remap=True, compress=True)
    for c in (coll,):
        bpy.data.collections.remove(c)
    clear_scene()
    for a in list(bpy.data.actions):
        bpy.data.actions.remove(a)
    with bpy.data.libraries.load(lib, link=True, relative=False) as (src, dst):
        dst.collections = ["LibColl"]
    linked = bpy.data.collections["LibColl"]
    inst = new_object("Instance", None)
    inst.instance_type, inst.instance_collection = "COLLECTION", linked
    user = new_object("User", grid_mesh("User"))
    user.data.materials.append(bpy.data.materials["LibMat"])
    if hasattr(linked, "override_create") and version() >= 290:
        lob = bpy.data.objects["LibCube"]
        ov = attempt("override", lob.override_create)
        if ov:
            link(ov)
            ov.location = (1, 2, 3)
            ov.modifiers[0].count = 5
        attempt("override mesh", bpy.data.meshes["LibMesh"].override_create)
        if hasattr(linked, "override_hierarchy_create"):
            attempt("override hierarchy", linked.override_hierarchy_create, bpy.context.scene, bpy.context.view_layer)


def theme_assets():
    """Asset marks, catalogues, tags, poses; image, movie clip, mask, text, line style data."""
    clear_scene()
    mat = bpy.data.materials.new("AssetMat")
    mat.use_nodes = True
    ob = new_object("AssetObject", grid_mesh("AssetMesh"))
    grp = bpy.data.node_groups.new("AssetGroup", "ShaderNodeTree")
    act = bpy.data.actions.new("AssetAction")
    for idb in (mat, ob, grp, act, bpy.data.worlds[0], bpy.data.scenes[0]):
        if not hasattr(idb, "asset_mark"):
            skip("assets", "no asset marks in this version")
            break
        idb.asset_mark()
        if idb.asset_data is None:
            continue
        ad = idb.asset_data
        ad.description, ad.author = "An asset", "Someone"
        ad.tags.new("tag")
        attempt("catalog", setattr, ad, "catalog_id", "11111111-2222-3333-4444-555555555555")
        ad["custom"] = 1.5
    txt = bpy.data.texts.new("Script.py")
    txt.write("import bpy\nprint('x')\n")
    txt.use_module = False
    im = image("Tiled", 8)
    im.source = "TILED" if "TILED" in enum_items(bpy.types.Image, "source") else "GENERATED"
    if hasattr(im, "tiles"):
        attempt("tile", lambda: im.tiles.new(1002, label="Second"))
    for k, gen in enumerate(enum_items(bpy.types.Image, "generated_type")):
        i = bpy.data.images.new("Gen" + gen.title(), 8, 8, float_buffer=bool(k % 2))
        i.generated_type = gen
        attempt("alpha", setattr, i, "alpha_mode", enum_items(bpy.types.Image, "alpha_mode")[k % 4])
        i.use_fake_user = True
    i = bpy.data.images.new("File", 8, 8)
    i.source, i.filepath, i.use_fake_user = "FILE", "//missing.png", True
    for k in range(2):
        mask = bpy.data.masks.new("Mask%d" % k)
        lay = mask.layers.new(name="Layer")
        sp = lay.splines.new()
        sp.points.add(3)
        for j, p in enumerate(sp.points):
            p.co = (0.1 * j, 0.2 * j)
        if k:
            vary(lay, 1)
            vary(sp, 1)
    for k in range(3):
        ls = bpy.data.linestyles.new("Line%d" % k)
        if k:
            vary(ls, k)
        for group, kinds in (("color_modifiers", "LineStyleColorModifier"), ("alpha_modifiers", "LineStyleAlphaModifier"),
                             ("thickness_modifiers", "LineStyleThicknessModifier"),
                             ("geometry_modifiers", "LineStyleGeometryModifier")):
            for kind in enum_items(getattr(bpy.types, kinds), "type"):
                md = attempt("line style " + kind, getattr(ls, group).new, kind.title(), kind)
                if md and k:
                    vary(md, 1)
        ls.use_nodes = k == 2
    fs = bpy.context.view_layer.freestyle_settings
    bpy.context.scene.render.use_freestyle = True
    vl = bpy.context.view_layer
    attempt("freestyle", lambda: setattr(vl, "use_freestyle", True))
    for k in range(2):
        s = attempt("line set", fs.linesets.new, "Set%d" % k)
        if s:
            s.linestyle = bpy.data.linestyles["Line%d" % k]
            if k:
                vary(s, 1)
    cf = attempt("cache file", lambda: bpy.ops.cachefile.open(filepath="//missing.abc"))
    del cf


def theme_render():
    """Scenes, view layers, cameras, lights, worlds and Cycles settings off their defaults."""
    clear_scene()
    engines = ["BLENDER_EEVEE", "BLENDER_EEVEE_NEXT", "CYCLES", "BLENDER_WORKBENCH"]
    for k, engine in enumerate(engines):
        sc = bpy.data.scenes.new("Scene%d" % k)
        if attempt("engine " + engine, setattr, sc.render, "engine", engine) is None and sc.render.engine != engine:
            pass
        for part in ("render", "eevee", "cycles", "view_settings", "display_settings", "display", "unit_settings",
                     "cycles_curves", "sequencer_colorspace_settings", "safe_areas", "tool_settings"):
            s = getattr(sc, part, None)
            if s is not None and k:
                vary(s, k, keep=("engine", "use_lock_interface", "lock_object_mode", "filepath", "resolution_x",
                                 "resolution_y", "tile_size", "samples", "preview_samples", "device", "shading_system"))
        for n, kind in enumerate(("image_settings", "ffmpeg", "bake")):
            s = getattr(sc.render, kind, None)
            if s is not None and k:
                vary(s, k)
        formats = enum_items(bpy.types.ImageFormatSettings, "file_format")
        attempt("format", setattr, sc.render.image_settings, "file_format", (["PNG", "FFMPEG", "OPEN_EXR", "JPEG"])[k])
        del formats
        vl = sc.view_layers[0]
        if k:
            vary(vl, k)
            for part in ("cycles", "eevee"):
                s = getattr(vl, part, None)
                if s is not None:
                    vary(s, k)
        extra = attempt("view layer", sc.view_layers.new, "Second")
        if extra and hasattr(extra, "aovs"):
            aov = attempt("aov", extra.aovs.add)
            if aov:
                aov.name, aov.type = "Aov", "VALUE"
        vary(sc, k, keep=("camera", "background_set", "active_clip", "use_nodes", "frame_current", "frame_end"))
        cam = bpy.data.cameras.new("Camera%d" % k)
        if k:
            vary(cam, k)
            vary(cam.dof, k)
            if hasattr(cam, "cycles"):
                vary(cam.cycles, k)
            bg = cam.background_images.new()
            bg.image = image()
            vary(bg, k)
        co = bpy.data.objects.new(cam.name, cam)
        sc.collection.objects.link(co)
        sc.camera = co
        for kind in ("POINT", "SUN", "SPOT", "AREA"):
            la = bpy.data.lights.new("%s%d" % (kind.title(), k), kind)
            if k:
                vary(la, k, keep=("use_nodes",))
                if hasattr(la, "cycles"):
                    vary(la.cycles, k)
            lo = bpy.data.objects.new(la.name, la)
            sc.collection.objects.link(lo)
        mob = bpy.data.objects.new("Mesh%d" % k, grid_mesh("RenderMesh%d" % k))
        if k and hasattr(mob, "cycles"):
            vary(mob.cycles, k)
        if k and hasattr(mob, "cycles_visibility"):
            vary(mob.cycles_visibility, k)
        if k and hasattr(mob.data, "cycles"):
            vary(mob.data.cycles, k)
        mat = bpy.data.materials.new("RenderMat%d" % k)
        mat.use_nodes = True
        if k and hasattr(mat, "cycles"):
            vary(mat.cycles, k)
        mob.data.materials.append(mat)
        sc.collection.objects.link(mob)
        w = bpy.data.worlds.new("World%d" % k)
        w.use_nodes = k % 2 == 0
        if k:
            vary(w, k, keep=("use_nodes",))
            for part in ("light_settings", "mist_settings", "cycles", "cycles_visibility"):
                s = getattr(w, part, None)
                if s is not None:
                    vary(s, k)
        sc.world = w
        coll = bpy.data.collections.new("Coll%d" % k)
        sc.collection.children.link(coll)
        sub = bpy.data.collections.new("Sub%d" % k)
        coll.children.link(sub)
        attempt("collection colour", setattr, coll, "color_tag", "COLOR_01")
        coll.hide_render = bool(k % 2)
        lc = vl.layer_collection.children[0]
        lc.exclude = k == 1
        lc.holdout = k == 2
        attempt("line art", setattr, coll, "lineart_usage", "EXCLUDE")


def theme_editors():
    """Screens with every editor type, each with settings off its defaults."""
    screen = bpy.context.window.screen if bpy.context.window else bpy.data.screens[0]
    areas = list(screen.areas)
    kinds = [k for k in enum_items(bpy.types.Area, "ui_type")] or enum_items(bpy.types.Area, "type")
    if not kinds:
        kinds = enum_items(bpy.types.Area, "type")
    big = max(areas, key=lambda a: a.width * a.height)
    kept = [a.type for a in areas]
    for k, kind in enumerate(enum_items(bpy.types.Area, "type")):
        if kind in ("EMPTY", "TOPBAR", "STATUSBAR", "INFO_HEADER"):
            continue
        for area in ([big] if k % 2 else areas[:2]):
            attempt("area " + kind, setattr, area, "type", kind)
            space = area.spaces.active
            if space and space.type == kind and area == big:
                vary(space, 1)
                for part in ("overlay", "shading", "gizmo", "uv_editor", "dopesheet", "cache_overlay", "timeline_overlay",
                             "preview_overlay", "params"):
                    s = getattr(space, part, None)
                    if s is not None:
                        vary(s, 1, keep=("directory", "filename", "type", "light", "studio_light"))
    # As they were: 5.3 crashes opening a file whose visible area is a node editor it has not drawn.
    for area, kind in zip(areas, kept):
        attempt("area", setattr, area, "type", kind)
    # (The workspace stays as it is.)
    wm = bpy.context.window_manager
    xr = getattr(wm, "xr_session_settings", None)
    if xr is not None:
        vary(xr, 1)


def theme_gpencilanim():
    """Grease pencil before 4.3 whose layer animation moves to an object that has no action yet:
    tint, thickness, thickness factor and layer transforms keyed on the data (in a group), drivers
    on layers, and on the second one an action held aside by NLA tweak mode (the temporary one)."""
    clear_scene()
    if version() >= 403:
        skip("gpencilanim", "only before 4.3")
        return
    bpy.context.scene.frame_set(1)
    for n in (1, 2):
        ob, _ = gpencil_legacy("Anim%d" % n, n)
        gp = ob.data
        keyed = [('layers["Layer1"].tint_factor', -1), ('layers["Layer1"].tint_color', -1),
                 ('layers["Layer2"].line_change', -1), ("pixel_factor", -1), ('layers["Layer2"].location', -1)]
        drive_and_key(gp, keyed, "AnimLayers%d" % n)
        for path, index in (('layers["Layer0"].tint_factor', -1), ('layers["Layer0"].line_change', -1),
                            ('layers["Layer2"].location', 1)):
            fc = attempt("driver " + path, gp.driver_add, path, index)
            if fc is not None:
                fc.driver.type = "AVERAGE"
        if n == 2:
            strip_action = bpy.data.actions.new("AnimStrip2")
            for path, group in (('layers["Layer1"].tint_factor', "Layer1"), ('layers["Layer0"].tint_factor', "")):
                fc = strip_action.fcurves.new(path, index=0, action_group=group) if group else strip_action.fcurves.new(path)
                fc.keyframe_points.insert(1, 0.1)
                fc.keyframe_points.insert(20, 0.6)
            adt = gp.animation_data
            track = adt.nla_tracks.new()
            strip = track.strips.new("Strip2", 1, strip_action)
            adt.nla_tracks.active = track
            strip.select = True
            attempt("tweak mode", setattr, adt, "use_tweak_mode", True)
            print("tweak", adt.use_tweak_mode, adt.action and adt.action.name)


def theme_names():
    """New data-blocks that versioning adds among others of their kind: names not in order, in both
    cases, and names that are taken and end in a number (with smaller numbers free)."""
    clear_scene()
    scene = bpy.context.scene
    scene.frame_set(1)
    if version() < 403:
        # Each becomes new grease pencil; one that is the annotation too is copied for that.
        for n, name in enumerate(("Stroke.005", "apple", "Cherry", "banana.002")):
            ob, _ = gpencil_legacy("Names%d" % n, 1)
            ob.data.name = name
            # Animation that moves to the object, which has no action: a new one is named after it.
            drive_and_key(ob.data, [('layers["Layer1"].tint_factor', -1)], ("walk.004", "Zoo", "Walk.004", "run")[n])
        scene.grease_pencil = bpy.data.grease_pencils["Stroke.005"]
        bpy.data.grease_pencils.new("Stroke.002")
        bpy.data.actions.new("walk")
        bpy.data.actions.new("Walk.002")
    # The compositing nodes of a scene became a node group.
    other = bpy.data.scenes.new("Other")
    for sc in (scene, other):
        if version() < 500:
            sc.use_nodes = True
    for kind, names in (("GeometryNodeTree", ("Zebra", "alpha.001", "Realize Instances 2.93 Legacy", "Auto Smooth")),
                        ("ShaderNodeTree", ("mid", "Compositing Nodetree", "beta")),
                        ("CompositorNodeTree", ("Compositing Nodetree.002", "Compositor Nodetree", "Gamma"))):
        for name in names:
            attempt("group " + name, bpy.data.node_groups.new, name, kind)
    for name in ("smooth", "Smooth.003"):
        me = grid_mesh(name)
        attempt("auto smooth", setattr, me, "use_auto_smooth", True)
        attempt("auto smooth", setattr, me, "auto_smooth_angle", 0.7)
        for p in me.polygons:
            p.use_smooth = True
        new_object(name, me)


def theme_nodeanim():
    """Animation of the inputs of nodes that gained some since: by an action, by drivers, and by the
    strips of the NLA, two materials sharing one action."""
    clear_scene()
    bpy.context.scene.frame_set(1)
    mats = []
    for n in range(3):
        mat = bpy.data.materials.new("Animated%d" % n)
        mat.use_nodes = True
        mats.append(mat)
        tree = mat.node_tree
        node = next(x for x in tree.nodes if x.type == "BSDF_PRINCIPLED")
        node.name = 'Shader "%d"' % n
        paths = ['nodes["Shader \\"%d\\""].inputs[%d].default_value' % (n, i) for i in range(len(node.inputs))]
        keyed = [p for p, s in zip(paths, node.inputs) if s.name not in ("Normal", "Tangent", "Coat Normal")]
        for p in keyed[:8] + keyed[-3:]:
            for frame in (1, 20):
                attempt("key " + p, tree.keyframe_insert, p, frame=frame)
        for p in keyed[9:12]:
            fc = attempt("driver " + p, tree.driver_add, p)
            for c in (fc if isinstance(fc, list) else [fc] if fc else []):
                c.driver.type = "AVERAGE"
        if tree.animation_data and tree.animation_data.action:
            tree.animation_data.action.name = "Inputs%d" % n
    # The third is animated by a strip only.
    adt = mats[2].node_tree.animation_data
    track = adt.nla_tracks.new()
    attempt("strip", track.strips.new, "Strip", 1, adt.action)
    adt.action = None
    # A copy uses the same action.
    copy = mats[0].copy()
    copy.name = "Copy"
    for i, mat in enumerate(mats + [copy]):
        me = grid_mesh("Plane%d" % i)
        me.materials.append(mat)
        new_object("Plane%d" % i, me)


THEMES = {
    "nodes_shader": theme_nodes_shader,
    "nodes_geometry": theme_nodes_geometry,
    "nodes_compositor": theme_nodes_compositor,
    "rig": theme_rig,
    "strips": theme_strips,
    "gpencil": theme_gpencil,
    "gpencilanim": theme_gpencilanim,
    "names": theme_names,
    "nodeanim": theme_nodeanim,
    "curves": theme_curves,
    "particles": theme_particles,
    "modifiers": theme_modifiers,
    "paint": theme_paint,
    "shapekeys": theme_shapekeys,
    "linked": theme_linked,
    "assets": theme_assets,
    "render": theme_render,
    "editors": theme_editors,
}
THEME_ORDER = list(THEMES)


def main():
    rest = sys.argv[sys.argv.index("--") + 1:]
    out_dir, tag, theme = rest[0], rest[1], rest[2]
    build = THEMES[theme]
    if theme == "linked":
        # Saved first, so library paths can be relative.
        slim()
        path = os.path.join(out_dir, "%s_%s.blend" % (tag, theme))
        bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)
        build(out_dir, tag)
        attempt("relative paths", bpy.ops.file.make_paths_relative)
    else:
        slim(keep_brushes=theme == "paint")
        build()
    path = os.path.join(out_dir, "%s_%s.blend" % (tag, theme))
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)
    print("saved", path, os.path.getsize(path))


if bpy is None:
    sys.exit(drive())
main()
