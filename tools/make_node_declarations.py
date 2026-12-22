# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Make crates/blenloader/src/versioning/node_declarations.txt.zst: which sockets and panels each node type has.

As a file is read the original gives every node the sockets and panels its type declares
(`node_verify_sockets`). The declarations are ported with the nodes themselves, later; until then
the loader takes them from here, read from new nodes the original made. Run inside Blender 5.3.1:

    blender -b --factory-startup --python-exit-code 1 --python make_node_declarations.py -- OUT.txt.zst BLENDER_SRC

Lines, their fields separated by tabs:
    N  idname  trees  state        a node type, the trees it was read in (S, G, C)
    I or O  identifier  name  idname  flags  min  max  value     a socket; flags: h hides its value,
                                   m takes many links, u is unavailable; numbers as their bytes
    P  identifier  collapsed       a panel
State: "=" always these sockets; "~" these sockets, of which some are available only with some of the
node's options; "!" which sockets there are depends on the node (its options, items, the group or
data-block it uses, the node it is paired with): no sockets follow. Found by setting the options of
each node, all of them together where that are not too many. After it a "c" where the declaration looks
at the node or its tree (`is_context_dependent`), read from the source: the original refreshes those at
other times; and an "s" where the type has storage: a node of it without is one of an undefined type.
"""

import ctypes
import glob
import itertools
import os
import re
import sys

import bpy
import zstandard

TREES = [("S", "ShaderNodeTree"), ("G", "GeometryNodeTree"), ("C", "CompositorNodeTree")]
# What these have follows from the tree around them or the data-block they use, which no option tells.
BY_CONTEXT = {
    "NodeGroupInput", "NodeGroupOutput", "NodeReroute", "NodeFrame", "ShaderNodeGroup", "GeometryNodeGroup",
    "CompositorNodeGroup", "NodeGroup", "ShaderNodeCustomGroup", "GeometryNodeCustomGroup", "CompositorNodeCustomGroup",
    "NodeCustomGroup", "ShaderNodeScript", "CompositorNodeImage", "CompositorNodeRLayers",
    "CompositorNodeCryptomatteV2", "CompositorNodeCryptomatte", "CompositorNodeSwitchView",
    # The inputs of zones, made for the output they are paired with.
    "GeometryNodeSimulationInput", "GeometryNodeRepeatInput", "GeometryNodeForeachGeometryElementInput",
    "NodeClosureInput",
}
# bNodeSocket::default_value.
DEFAULT_VALUE = 240
# Where the values of each type are: the value's offset and size, then those of its limits.
NUMBERS = {
    "VALUE": (4, 4, 8, 12), "INT": (4, 4, 8, 12), "VECTOR": (4, 16, 20, 24), "INT_VECTOR": (4, 12, 16, 20),
    "RGBA": (0, 16, None, None), "BOOLEAN": (0, 1, None, None), "ROTATION": (0, 12, None, None),
    "MENU": (0, 4, None, None),
}
MOST_SETTINGS = 1500


def bytes_at(at, offset, size):
    return "-" if offset is None else ctypes.string_at(at + offset, size).hex()


def socket_line(kind, s):
    at = ctypes.c_uint64.from_address(s.as_pointer() + DEFAULT_VALUE).value
    low, high, value = "-", "-", "-"
    if s.type in NUMBERS and at:
        o, size, a, b = NUMBERS[s.type]
        value, low, high = bytes_at(at, o, size), bytes_at(at, a, 4), bytes_at(at, b, 4)
    elif s.type == "STRING":
        value = s.default_value.encode().hex() or "-"
    flags = ("h" if s.hide_value else "") + ("m" if s.is_multi_input else "")
    assert not any(c in s.identifier + s.name for c in "\t\n")
    return (kind, s.identifier, s.name, s.bl_idname, flags, low, high, value), s.enabled


def read(node):
    """What the node has, and which of its sockets are available."""
    lines = [socket_line("I", s) for s in node.inputs] + [socket_line("O", s) for s in node.outputs]
    panels = [("P", str(p.identifier), str(int(p.is_collapsed))) for p in node.panel_states]
    return ([line for line, _ in lines], panels), [on for _, on in lines]


def options(node):
    """Whether the node's sockets can depend on more than options, and the options with their values."""
    base = {p.identifier for p in bpy.types.Node.bl_rna.properties}
    more, out = False, []
    for p in node.bl_rna.properties:
        if p.identifier in base:
            continue
        if p.type == "COLLECTION":
            more = True
        elif p.type == "POINTER" and isinstance(p.fixed_type, bpy.types.Struct) and p.fixed_type.identifier == "Node":
            more = True
        elif p.is_readonly:
            continue
        elif p.type == "ENUM" and not p.is_enum_flag:
            out.append((p.identifier, [i.identifier for i in p.enum_items]))
        elif p.type == "BOOLEAN" and not p.is_array:
            out.append((p.identifier, [False, True]))
        elif p.type == "INT" and not p.is_array and p.hard_max - p.hard_min < 10:
            out.append((p.identifier, list(range(p.hard_min, p.hard_max + 1))))
    return more, out


def differs(node, before):
    """`!` or `~` once an option changes what the node has, `=` when none does."""
    more, opts = options(node)
    if more:
        return "!"
    total = 1
    for _, values in opts:
        total *= max(len(values), 1)
    if total <= MOST_SETTINGS:
        settings = itertools.product(*[[(name, v) for v in values] for name, values in opts])
    else:
        settings = [((name, v),) for name, values in opts for v in values]
        settings += [(a, b) for a, b in itertools.combinations([s[0] for s in settings], 2) if a[0] != b[0]][:MOST_SETTINGS]
    state = "="
    for setting in settings:
        for name, value in setting:
            try:
                setattr(node, name, value)
            except TypeError:
                pass  # Not one of the menu's items now.
        # The defaults of sockets are only given to new ones.
        (now, on) = read(node)
        if now != before[0]:
            return "!"
        if on != before[1]:
            state = "~"
    return state


def node_types():
    """Every node type of the program (the classes are only made when they are asked for)."""
    for name in dir(bpy.types):
        t = getattr(bpy.types, name, None)
        if isinstance(t, type) and issubclass(t, bpy.types.NodeInternal) and t is not bpy.types.NodeInternal:
            yield name


def context_dependent(src):
    """The types whose declaration is made with the node or tree at hand."""
    out = set()
    for path in glob.glob(os.path.join(src, "source", "blender", "nodes", "*", "nodes", "*.cc")):
        with open(path, encoding="utf-8") as f:
            text = f.read()
        if re.search(r"\b(node|tree)_or_null\(\)", text):
            out.update(re.findall(r'type_base\w*\(\s*&\w+,\s*"(\w+)"', text))
    assert "ShaderNodeBsdfPrincipled" in out and "ShaderNodeMath" not in out and len(out) > 80, len(out)
    return out


def with_storage(src):
    """The types that name a storage struct (`node_type_storage`)."""
    out = set()
    for path in glob.glob(os.path.join(src, "source", "blender", "nodes", "*", "nodes", "*.cc")):
        with open(path, encoding="utf-8") as f:
            text = f.read()
        idname = None
        for m in re.finditer(r'type_base\w*\(\s*&?\w+,\s*"(\w+)"|node_type_storage\(\s*\*?\w+,\s*"(\w+)"', text):
            if m[1]:
                idname = m[1]
            elif idname:
                out.add(idname)
    assert "GeometryNodeSubdivisionSurface" in out and "ShaderNodeMath" not in out and len(out) > 120, len(out)
    return out


def main():
    out, src = sys.argv[sys.argv.index("--") + 1:][:2]
    by_context, storage = context_dependent(src), with_storage(src)
    kinds = [(letter, bpy.data.node_groups.new(kind, kind)) for letter, kind in TREES]
    text, counts = [], {}
    for idname in sorted(node_types()):
        seen = []
        for letter, tree in kinds:
            try:
                node = tree.nodes.new(idname)
            except RuntimeError:
                continue
            before = read(node)
            state = "!" if idname in BY_CONTEXT else differs(node, before)
            tree.nodes.clear()
            same = next((s for s in seen if s[1:] == [before, state]), None)
            if same:
                same[0] += letter
            else:
                seen.append([letter, before, state])
        for letters, ((sockets, panels), on), state in seen:
            marks = ("c" if idname in by_context else "") + ("s" if idname in storage else "")
            text.append(("N", idname, letters, state + marks))
            counts[state] = counts.get(state, 0) + 1
            if state != "!":
                for line, available in zip(sockets, on):
                    text.append((*line[:4], line[4] + ("" if available else "u"), *line[5:]))
                text += panels
    assert sum(counts.values()) > 400, counts
    data = "".join("\t".join(line) + "\n" for line in text).encode()
    with open(out, "wb") as f:
        f.write(zstandard.ZstdCompressor(level=19).compress(data))
    print("DECLARATIONS", counts, len(data), "bytes")
    for line in text:
        if line[0] == "N" and line[3][0] == "!":
            print("BY NODE", line[1], line[2])


main()
