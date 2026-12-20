"""Makes crates/bmesh/src/bmesh_opdefines.rs from the original's operator table.

gen_opdefines.py OPDEFINES.cc OUT.rs EXEC_DIR: operators whose `pub(crate) fn bmo_NAME_exec` is found in
EXEC_DIR are linked, the others are marked as not ported.
"""
import glob
import os
import re
import sys

src, out, execdir = sys.argv[1:4]
text = open(src, encoding="utf-8").read()
text = re.sub(r'"""', "", text)

VALUES = {
    "SUBD_FALLOFF_SMOOTH": 0, "SUBD_FALLOFF_SPHERE": 1, "SUBD_FALLOFF_ROOT": 2, "SUBD_FALLOFF_SHARP": 3,
    "SUBD_FALLOFF_LIN": 4, "SUBD_FALLOFF_INVSQUARE": 7,
    "SUBD_CORNER_INNERVERT": 0, "SUBD_CORNER_PATH": 1, "SUBD_CORNER_FAN": 2, "SUBD_CORNER_STRAIGHT_CUT": 3,
    "SUBD_RING_INTERP_LINEAR": 0, "SUBD_RING_INTERP_PATH": 1, "SUBD_RING_INTERP_SURF": 2,
    "DEL_VERTS": 1, "DEL_EDGES": 2, "DEL_ONLYFACES": 3, "DEL_EDGESFACES": 4, "DEL_FACES": 5,
    "DEL_FACES_KEEP_BOUNDARY": 6, "DEL_ONLYTAGGED": 7,
    "BMO_DELIM_NORMAL": 1, "BMO_DELIM_MATERIAL": 2, "BMO_DELIM_SEAM": 4, "BMO_DELIM_SHARP": 8, "BMO_DELIM_UV": 16,
    "BMOP_POKE_MEDIAN_WEIGHTED": 0, "BMOP_POKE_MEDIAN": 1, "BMOP_POKE_BOUNDS": 2,
    "MOD_TRIANGULATE_NGON_BEAUTY": 0, "MOD_TRIANGULATE_NGON_EARCLIP": 1,
    "MOD_TRIANGULATE_QUAD_BEAUTY": 0, "MOD_TRIANGULATE_QUAD_FIXED": 1, "MOD_TRIANGULATE_QUAD_ALTERNATE": 2,
    "MOD_TRIANGULATE_QUAD_SHORTEDGE": 3, "MOD_TRIANGULATE_QUAD_LONGEDGE": 4,
}
# The other enums: read from the headers.
root = os.path.join(os.path.dirname(src), "..", "..")
HEADERS = [os.path.join(root, "bmesh", "intern", "bmesh_operators.hh"), os.path.join(root, "bmesh", "intern", "bmesh_operator_api.hh"),
           os.path.join(root, "makesdna", "DNA_modifier_types.h"), os.path.join(root, "makesdna", "DNA_curveprofile_types.h")]
for h in HEADERS:
    t = re.sub(r"/\*.*?\*/", "", open(h, encoding="utf-8").read(), flags=re.S)
    t = re.sub(r"//[^\n]*", "", t)
    for body in re.findall(r"enum\s*(?:class)?\s*\w*\s*(?::\s*\w+)?\s*\{([^{}]*)\}", t):
        n = 0
        for item in body.split(","):
            item = item.strip()
            if not item:
                continue
            name, _, value = item.partition("=")
            name, value = name.strip(), value.strip()
            if value:
                try:
                    n = int(eval(re.sub(r"\b[A-Z_][A-Z_0-9a-z]*\b", lambda m: str(VALUES[m.group()]), value.replace("u", ""))))
                except Exception:
                    continue
            if name in VALUES and VALUES[name] != n:
                print("differs:", name, VALUES[name], n)
            VALUES[name] = n
            n += 1

clean = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
clean = re.sub(r"//[^\n]*", "", clean)
# Slots for testing that Blender is built without.
clean = re.sub(r"#\s*ifdef USE_\w+.*?#\s*endif", "", clean, flags=re.S)
enums = {}
for name, body in re.findall(r"static BMO_FlagSet (\w+)\[\] = \{(.*?)\n\};", clean, flags=re.S):
    enums[name] = [(s, VALUES[v] if not re.match(r"-?\d+$", v) else int(v)) for v, s in re.findall(r"\{([\w-]+),\s*\"([^\"]*)\"\}", body)]


def split_braces(body):
    """The top level {...} items of a list."""
    items, depth, start = [], 0, 0
    for i, c in enumerate(body):
        if c == "{":
            if depth == 0:
                start = i
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                items.append(body[start + 1:i])
    return items


def slots(body):
    res = []
    for item in split_braces(body):
        m = re.match(r"\s*\"([^\"]+)\"\s*,\s*BMO_OP_SLOT_(\w+)\s*(?:,(.*))?$", item, flags=re.S)
        if not m:
            continue
        name, kind, rest = m.group(1), m.group(2), (m.group(3) or "").strip()
        if kind == "ELEMENT_BUF":
            mask = " | ".join(re.findall(r"BM_(?:VERT|EDGE|FACE)", rest))
            k = ("SlotKind::Elem(%s)" if "IS_SINGLE" in rest else "SlotKind::Elems(%s)") % mask
        elif kind == "MAPPING":
            sub = re.search(r"SUBTYPE_MAP_(\w+)", rest).group(1)
            k = "SlotKind::Map(MapKind::%s)" % {"EMPTY": "Empty", "ELEM": "Elem", "FLT": "Float", "INT": "Int", "BOOL": "Bool", "INTERNAL": "Internal"}[sub]
        elif kind == "INT" and "SUBTYPE_INT" in rest:
            e = re.findall(r"\bbmo_enum_\w+", rest)[0]
            k = "SlotKind::%s(%s)" % ("Flags" if "INT_FLAG" in rest else "Enum", e.upper())
        else:
            k = "SlotKind::" + {"BOOL": "Bool", "INT": "Int", "FLT": "Float", "PTR": "Ptr", "MAT": "Mat", "VEC": "Vec"}[kind]
        res.append((name, k))
    return res


ported = {}
for f in sorted(glob.glob(os.path.join(execdir, "*.rs"))):
    for n in re.findall(r"pub\(crate\) fn (bmo_\w+_exec)\(", open(f, encoding="utf-8").read()):
        ported[n] = os.path.basename(f)[:-3]
    for n in re.findall(r"pub\(crate\) fn (bmo_\w+_init)\(", open(f, encoding="utf-8").read()):
        ported[n] = os.path.basename(f)[:-3]

defs = {}
for name, body in re.findall(r"static BMOpDefine (bmo_\w+_def) = \{(.*?)\n\};", clean, flags=re.S):
    title = re.search(r"\"(\w+)\"", body).group(1)
    parts = split_braces(body)
    ex = re.search(r"\b(bmo_\w+_exec)\b", body).group(1)
    flags = re.findall(r"BMO_OPTYPE_FLAG_(\w+)", body)
    defs[name] = (title, slots(parts[0]), slots(parts[1]), ex, [f for f in flags if f != "NOP"])
order = re.findall(r"&(bmo_\w+_def)", clean[clean.index("bmo_opdefines[]"):])

w = []
w.append("""// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_opdefines.cc (v5.3.1), by tools/bmesh_opdefines.py.

//! Every operator's name, slots and what is done after it. Those without a function aren't ported yet.

use crate::bmesh_class::{BM_EDGE, BM_FACE, BM_VERT};
use crate::bmesh_operators::{
    EnumItems, MapKind, OPTYPE_NORMALS_CALC, OPTYPE_SELECT_FLUSH, OPTYPE_SELECT_VALIDATE, OPTYPE_UNTAN_MULTIRES, OpDefine,
    SlotKind, SlotType,
};
use crate::operators::*;
""")
used = set()
body = []
for d in order:
    title, sin, sout, ex, flags = defs[d]
    def fmt(ss):
        return "&[%s]" % ", ".join('slot("%s", %s)' % s for s in ss)
    for s in sin + sout:
        m = re.search(r"BMO_ENUM_\w+", s[1])
        if m:
            used.add(m.group())
    e = "Some(%s::%s)" % (ported[ex], ex) if ex in ported else "None"
    n = ex[:-4] + "init"
    i = "Some(%s::%s)" % (ported[n], n) if n in ported else "None"
    tf = " | ".join("OPTYPE_" + f for f in flags) or "0"
    body.append('    OpDefine { name: "%s", slots_in: %s, slots_out: %s, exec: %s, init: %s, type_flag: %s },' % (title, fmt(sin), fmt(sout), e, i, tf))
for name, items in enums.items():
    if name.upper() in used:
        w.append("const %s: EnumItems = &[%s];" % (name.upper(), ", ".join('("%s", %d)' % i for i in items)))
w.append("")
w.append("const fn slot(name: &'static str, kind: SlotKind) -> SlotType {\n    SlotType { name, kind }\n}\n")
w.append("/// `bmo_opdefines`.\npub static OP_DEFINES: &[OpDefine] = &[")
w += body
w.append("];")
open(out, "w", encoding="utf-8", newline="\n").write("\n".join(w) + "\n")
os.system('rustfmt --edition 2024 "%s"' % out)
print(len(order), "operators,", sum(1 for d in order if defs[d][3] in ported), "ported")
missing = [defs[d][0] for d in order if defs[d][3] not in ported]
print("missing:", " ".join(missing))
