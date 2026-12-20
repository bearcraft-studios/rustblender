# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Converts the menus that are one of some tables, and the ranges told by the data's own members.

    py -3 convert_items.py BLENDER_SRC CACHE_FILE

Output: ../src/runtime/items.rs. As with convert_access.py, a function with anything this script
doesn't know stays to be ported by hand.
"""

import os
import re
import sys

import convert
import convert_access
import cpp
import dna_defaults
from convert_access import Body, Cant, statements

HERE = os.path.dirname(os.path.abspath(__file__))
TABLE = r"(?:(?:static|const) )*EnumPropertyItem {}\[\] = \{{.*?\n\s*\}};"
SIGNATURE = re.compile(r"^(?:static )?(const EnumPropertyItem \*|void )(rna_\w+_(?:itemf|range))\(([^)]*)\)\n\{\n(.*?)^\}", re.M | re.S)


# Tables the hand-written callbacks use that are not among the definitions.
EXTRA = {
    "rna_constraint.cc": ["owner_space_object_items", "owner_space_pchan_items", "target_space_object_items",
                          "target_space_pchan_items"],
    "rna_object_force.cc": ["effector_shape_items", "curve_shape_items", "empty_shape_items", "vortex_shape_items",
                            "curve_vortex_shape_items", "empty_vortex_shape_items"],
    "rna_space.cc": ["buttons_context_items", "multiview_camera_items", "stereo3d_camera_items"],
    "rna_scene.cc": ["image_type_items", "multi_layer_image_type_items", "video_image_type_items"],
    "rna_brush.cc": ["sculpt_stroke_method_items", "prop_direction_items"],
    "rna_sculpt_paint.cc": ["rna_enum_particle_edit_disconnected_hair_brush_items", "rna_enum_particle_edit_hair_brush_items",
                            "particle_edit_cache_brush_items"],
}


class Maker:
    def __init__(self, c, dna, consts):
        self.c, self.dna, self.consts = c, dna, consts
        self.where, self.added, self.extra = {}, {}, {}
        d = os.path.join(HERE, "../src/define")
        for n in sorted(os.listdir(d)):
            if n.startswith("rna_"):
                for t in re.findall(r"^pub(?:\(crate\))? static (\w+): &\[EnumPropertyItem\]",
                                    open(os.path.join(d, n), encoding="utf-8").read(), re.M):
                    self.where.setdefault(t, []).append(n[:-3])

    def table_text(self, m, indent):
        return self.c.table(self.c.expand(cpp.tokenize(m[0][:-1]), self.macros), indent, False)

    def table(self, name, local):
        """A table by name: the function's own, the file's, or that of the definitions."""
        if name in local:
            return name
        here = self.file.replace(".cc", "")
        if here in self.where.get(name, []):
            return f"define::{here}::{name}"
        m = re.search(r"^" + TABLE.format(name), self.text, re.M | re.S)
        if m:
            key = f"{here}_{name}"
            if key not in self.added:
                t = self.table_text(m, "")
                self.added[key] = t.replace(f"static {name}:", f"pub(super) static {key}:", 1)
            return key
        if len(self.where.get(name, [])) == 1:
            return f"define::{self.where[name][0]}::{name}"
        raise Cant(f"table {name}")

    def returned(self, body, st, local):
        if not st:
            raise Cant("returns nothing")
        s = st[0]
        if isinstance(s, str):
            m = re.match(r"return (\w+)$", s)
            if not m:
                raise Cant("return")
            return f"Ok(Cow::Borrowed({self.table(m[1], local)}))"
        if s[0] == "if":
            then = self.returned(body, s[2], local)
            other = self.returned(body, s[3] if s[3] is not None else st[1:], local)
            return f"if {body.expr(cpp.Parser(s[1]).expr(), 'bool')} {{ {then} }} else {{ {other} }}"
        # A switch: the first case with the value, in order.
        out, default = "", None
        x = body.expr(cpp.Parser(s[1]).expr(), "i32")
        for labels, then in s[2]:
            if None in labels:
                default = self.returned(body, then, local)
            else:
                values = ", ".join(body.expr(cpp.Parser(v).expr(), "i32") for v in labels)
                out += f"if [{values}].contains(&({x})) {{ {self.returned(body, then, local)} }} else "
        if default is None:
            default = self.returned(body, st[1:], local)
        return out + f"{{ {default} }}"

    def declared(self, body, st):
        head = ""
        while st and isinstance(st[0], str) and (m := convert_access.DECL.match(st[0])):
            if m[1] != (m[3] or m[5]):
                raise Cant("declaration")
            body.layout(m[1])
            own = m[4] == "owner_id"
            body.vars[m[2]] = m[1]
            body.base[m[2]] = "p.owner_id.ok_or(rna::RnaError::NoData)?" if own else "p.dna()?"
            head += f"let {m[2]}: &dna::{m[1]} = {'r.id' if own else 'r.dna'}(p)?; "
            st = st[1:]
        while head and st and isinstance(st[0], str) and (m := convert_access.DECL2.match(st[0])):
            body.through(m)
            head += f"let {m[2]}: &dna::{m[1]} = r.main()?.dna({body.base[m[2]]})?; "
            st = st[1:]
        return head, st

    def menu(self, body, text):
        local, inner = {}, ""
        for m in re.finditer(TABLE.format(r"(\w+)"), text, re.S):
            local[m[1]] = True
            inner += self.table_text(m, "") + " "
        text = re.sub(TABLE.format(r"\w+"), "", text, flags=re.S)
        head, st = self.declared(body, statements(cpp.tokenize(text)))
        return "EnumItems", f"|{'r, p' if head else '_, _'}, _| {{ {inner}{head}{self.returned(body, st, local)} }}"

    def range(self, body, params, text):
        names = {}
        for p, f in zip(params[1:], ("min", "max", "softmin", "softmax")):
            m = re.match(r"(int|float) \*\s*(\w*)$", p)
            if not m:
                raise Cant("signature")
            ty = {"int": "i32", "float": "f32"}[m[1]]
            if m[2]:
                names[m[2]] = f
        head, st = self.declared(body, statements(cpp.tokenize(text)))

        def lines(st):
            out = ""
            for s in st:
                if not isinstance(s, str):
                    if s[0] != "if":
                        raise Cant("switch")
                    out += f"if {value(s[1], 'bool')} {{ {lines(s[2])}}} "
                    out += f"else {{ {lines(s[3])}}} " if s[3] is not None else ""
                    continue
                m = re.match(r"\*(\w+) = (.*)$", s)
                if not m or m[1] not in names:
                    raise Cant("range " + s[:34])
                out += f"v.{names[m[1]]} = {value(cpp.tokenize(m[2]), ty)}; "
            return out

        def value(toks, want):
            e = cpp.Parser(toks).expr()
            if e[:2] == ("un", "*") and e[2][0] == "name" and e[2][1] in names:
                return f"v.{names[e[2][1]]}"
            return body.expr(e, want)
        return ("IntRange" if ty == "i32" else "FloatRange"), f"|{'r, p' if head else '_, _'}, v| {{ {head}{lines(st)}Ok(()) }}"


def main():
    src, cache = sys.argv[1:3]
    consts = cpp.Constants.load(src, cache)
    dna = dna_defaults.Defaults(src, consts)
    c = convert.Converter(src, consts)
    c.index = c.row = None
    c.known, c.vars, c.local_values, c.in_bin, c.into = set(), {}, {}, False, False
    c.file, c.scope = "rna", ["blender"]
    make = Maker(c, dna, consts)
    uses = "".join(open(os.path.join(HERE, "../src/define", n), encoding="utf-8").read()
                   for n in os.listdir(os.path.join(HERE, "../src/define")))
    wanted = set(re.findall(r'Some\("(rna_\w+)"\)', uses))
    for n in os.listdir(os.path.join(HERE, "../src/runtime")):
        if n != "items.rs":
            wanted -= set(re.findall(r'"(rna_\w+)"', open(os.path.join(HERE, "../src/runtime", n), encoding="utf-8").read()))
    d, rows, files, why, tried = os.path.join(src, "source/blender/makesrna/intern"), [], set(), {}, 0
    for n in sorted(os.listdir(d)):
        if not (n.startswith("rna_") and n.endswith(".cc")):
            continue
        make.file = n
        make.text, defines = cpp.preprocess(open(os.path.join(d, n), encoding="utf-8").read(), cpp.DEFINES | {"RNA_RUNTIME"})
        make.macros = {d[1]: (d[2], cpp.tokenize(d[3])) for d in defines}
        consts.read(os.path.join(d, n))
        for t in EXTRA.get(n, []):
            make.extra[t] = make.table(t, {})
        for m in SIGNATURE.finditer(make.text):
            name, params = m[2], [" ".join(p.split()) for p in m[3].split(",")]
            if name not in wanted:
                continue
            tried += 1
            body = Body(dna, consts)
            try:
                kind, rust = make.menu(body, m[4]) if name.endswith("itemf") else make.range(body, params, m[4])
            except (Cant, convert.Cant, cpp.Unknown, SyntaxError, IndexError, TypeError, KeyError, StopIteration) as e:
                why.setdefault(str(e)[:40], []).append(name)
                continue
            rows.append(f'    ("{name}", Func::{kind}({rust})),\n')
            files.add(n)
    with open(os.path.join(HERE, "../src/runtime/items.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by tools/convert_items.py;
// run it again rather than change this:
%s
//! Menus that are one of some tables, and ranges told by the data's own members.

use crate::consts::{self, *};
use crate::define;
use rna::{EnumPropertyItem, Func, Registry, item, item_opt};
use std::borrow::Cow;
use std::mem::offset_of;

%s
%s
static FUNCS: &[(&str, Func)] = &[
%s];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
""" % ("".join(f"// {x}\n" for x in sorted(files)), "\n".join(make.added[k] for k in sorted(make.added)),
       "".join(f"pub(super) use {v if '::' in v else 'self::' + v}{'' if v.endswith('::' + k) else ' as ' + k};\n" for k, v in sorted(make.extra.items())), "".join(sorted(rows))))
    print(f"{len(rows)} of {tried} menus and ranges converted")
    for k, v in sorted(why.items(), key=lambda x: -len(x[1]))[:30]:
        print("  ", len(v), k, *v[:4])


if __name__ == "__main__":
    main()
