# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Converts the properties node types define for themselves (`node_rna` in
source/blender/nodes/*/nodes/node_*.cc, through NOD_rna_define.hh) to Rust. Part of convert.py.

Output: ../src/define/node_rna.rs. Callbacks that pick some of an enum's items by a plain list are
converted with it; the others stay seams named `<node>.<property>.items`.
"""

import os
import re

import cpp

HERE = os.path.dirname(os.path.abspath(__file__))
TABLE = re.compile(r"(?:(?:static|const) )*EnumPropertyItem (\w+)\[\] = \{.*?\};", re.S)
ARRAY = re.compile(r"const std::array<EnumPropertyItem, \d+> (\w+) = \{(\{.*?\n?\s*\})\};", re.S)


def write(c):
    """Writes node_rna.rs with a converter that has read the definitions."""
    consts, src = c.c, c.src
    c.file, c.scope, c.vars = "nodes", ["blender", "nodes"], {}
    # Only the tables other files can use: the nodes' own go before them.
    define, shared = os.path.join(HERE, "../src/define"), {}
    for n in os.listdir(define):
        if n.startswith("rna_"):
            text = open(os.path.join(define, n), encoding="utf-8").read()
            shared |= {t: "items" for t in re.findall(r"^pub static (\w+): &\[EnumPropertyItem\]", text, re.M)}
    funcs, names, filters, files, left, count = "", [], "", set(), [], 0
    base = os.path.join(src, "source/blender/nodes")
    for d, _, ns in sorted(os.walk(base)):
        for n in sorted(ns):
            path = os.path.join(d, n)
            if not n.endswith(".cc") or "RNA_def_node_" not in (raw := open(path, encoding="utf-8").read()):
                continue
            text, _ = cpp.preprocess(raw, cpp.DEFINES)
            body = re.findall(r"^static void node_rna\(StructRNA \*srna\)\n\{\n(.*?)^\}", text, re.M | re.S)
            idnames = re.findall(r"_type_base\(\s*[&\w.]+,\s*\"(\w+)\"", text)
            if len(body) != 1 or len(idnames) != 1:
                left.append((n, "not one node"))
                continue
            consts.read(path)
            text = ARRAY.sub(r"static const EnumPropertyItem \1[] = \2;", text)
            c.tables, node = dict(shared), idnames[0]
            storage = re.search(r"NODE_STORAGE_FUNCS\((\w+)\)", text)
            toks = c.expand(cpp.tokenize(body[0]), {})
            out = ""
            for k, t in enumerate(toks):
                if t.text == "RNA_def_property_translation_context":
                    args, _ = cpp.call_args(toks, k + 2)
                    out += f"    brna.def_property_translation_context(prop, Some({c.str_expr(cpp.Parser(args[1]).expr(), False)}));\n"
                if t.text == "RNA_def_property_update_runtime":
                    args, _ = cpp.call_args(toks, k + 2)
                    out += f'    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("{args[1][0].text}"));\n'
                if t.text not in ("RNA_def_node_enum", "RNA_def_node_boolean"):
                    continue
                prop = "let prop = " if k and toks[k - 1].text == "=" else ""
                args, _ = cpp.call_args(toks, k + 2)
                txt = ["".join((" " if x.sp and i else "") + x.text for i, x in enumerate(a)) for a in args]
                ident, name, descr = (c.str_expr(cpp.Parser(a).expr(), False) for a in args[1:4])
                is_enum = t.text.endswith("enum")
                a = args[5 if is_enum else 4:]
                texts = txt[5 if is_enum else 4:]
                m = re.match(r"NOD_(inline|storage)_(?:enum|boolean)_accessors\(([\w.]+)(?:, (.*))?\)$", texts[0])
                if not m or (m[1] == "storage" and not storage):
                    left.append((node, ident, texts[0]))
                    continue
                member = f'NodeMember::Inline("{m[2]}")' if m[1] == "inline" else \
                    f'NodeMember::Storage("{storage[1]}", "{m[2]}")'
                count += 1
                if not is_enum:
                    flag = c.int_expr(cpp.Parser(cpp.tokenize(m[3])).expr(), "i64")
                    default = texts[1] if len(texts) > 1 and texts[1] != "std::nullopt" else "false"
                    animate = texts[2] if len(texts) > 2 else "false"
                    out += f"    {prop}def_node_boolean(brna, srna, {ident}, {name}, {descr}, {member}, {flag}, {default}, {animate});\n"
                    continue
                items = re.sub(r"\.data\(\)$", "", txt[4])
                m = next((x for x in TABLE.finditer(text) if x[1] == items), None)
                if m or items not in shared:
                    if not m:
                        left.append((node, ident, "items " + items))
                        count -= 1
                        continue
                    if f"static {items}:" not in out:
                        out += c.table(c.expand(cpp.tokenize(m[0][:-1]), {}), "    ", False)
                default = "None"
                if len(a) > 1 and texts[1] != "std::nullopt":
                    default = f"Some({c.int_expr(cpp.Parser(a[1]).expr(), 'i32')})"
                func = "None"
                if len(a) > 2 and texts[2] != "nullptr":
                    func = f'Some("{node}.{ident[1:-1]}.items")'
                    s = " ".join(texts[2].split())
                    m = re.match(r"\[\]\([^)]*\) ?(?:-> const EnumPropertyItem \*)?\{ ?\*r_free = true; return enum_items_filter\((\w+), ?\[\]\(const EnumPropertyItem &item\) ?(?:-> bool ?)?"
                                  r"\{ return (!?)ELEM\(item\.value, ([^;]*)\); ?\}\); ?\}$", s)
                    if m and m[1] == items and items in shared:
                        values = [c.int_expr(cpp.Parser(cpp.tokenize(v)).expr(), "i32") for v in m[3].split(",")]
                        filters += (f'    ("{node}.{ident[1:-1]}.items", Func::EnumItems(|_, _, _| Ok(only({items}, '
                                    f'&[{", ".join(values)}], {"false" if m[2] else "true"})))),\n')
                animate = texts[3] if len(texts) > 3 else "false"
                out += (f"    {prop}def_node_enum(brna, srna, {ident}, {name}, {descr}, {items}, {member}, {default}, {func}, "
                        f"{animate});\n")
            if out:
                funcs += f"fn {node}(brna: &mut BlenderRna, srna: StructId) {{\n{out}}}\n\n"
                names.append(node)
                files.add(os.path.relpath(path, base).replace("\\", "/"))
    with open(os.path.join(HERE, "../src/define/node_rna.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2005-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the node_rna functions of these files of source/blender/nodes (v5.3.1) by
// tools/convert_node_rna.py; run it again rather than change this:
%s
//! The properties node types define for themselves when they are registered.

#[allow(clippy::wildcard_imports)]
use super::node_define::*;

%s/// The node types with properties of their own.
pub static NODE_RNA: &[(&str, fn(&mut BlenderRna, StructId))] = &[
%s];

/// The enums some nodes have only a part of.
pub static NODE_ITEMS: &[(&str, Func)] = &[
%s];
""" % ("".join(f"// {x}\n" for x in sorted(files)), funcs, "".join(f'    ("{n}", {n}),\n' for n in names), filters))
    print(f"{count} properties of {len(names)} node types, {filters.count('Func::')} item filters; left:", left)

