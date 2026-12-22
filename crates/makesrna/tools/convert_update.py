# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Converts the update callbacks that only tag the dependency graph and send notifiers.

    py -3 convert_update.py BLENDER_SRC

Output: ../src/runtime/update.rs. A function is converted when every one of its statements is a tag
or a notifier about the ID that owns the data (or a call of another function that is); the others
stay to be ported by hand.
"""

import os
import re
import sys

import cpp

HERE = os.path.dirname(os.path.abspath(__file__))


def functions(path):
    text, _ = cpp.preprocess(open(path, encoding="utf-8").read(), cpp.DEFINES | {"RNA_RUNTIME"})
    out = {}
    for m in re.finditer(r"^(?:static )?void (rna_\w+)\(([^)]*)\)\n\{\n(.*?)^\}", text, re.M | re.S):
        params = [p.strip() for p in m[2].split(",")]
        if len(params) == 3 and re.match(r"Main \*", params[0]) and re.match(r"PointerRNA \*", params[2]):
            names = [re.search(r"\*\s*(\w*)$", p)[1] for p in params]
            out[m[1]] = (names, [" ".join(s.split()) for s in m[3].split(";") if s.strip()])
    return out


def flags(s):
    """Flags by name, or None when they are more than that."""
    s = re.sub(r"IDRecalcFlag\((\w+)\)", r"\1", s.strip())
    if s == "0":
        return "0"
    parts = [p.strip() for p in s.split("|")]
    return " | ".join("consts::" + p for p in parts) if all(re.match(r"[A-Z]+_\w+$", p) for p in parts) else None


def convert(names, statements, known):
    """The calls of one function, or None."""
    _, scene, ptr = names
    owner, out = {f"{ptr}->owner_id"}, []
    for s in statements:
        m = re.match(r"(?:const )?(\w+) \*(\w+) = (?:id_cast<(?:const )?\w+ \*>|reinterpret_cast<\w+ \*>)\(" + re.escape(ptr)
                     + r"->owner_id\)$", s) or re.match(r"(ID) \*(\w+) = " + re.escape(ptr) + r"->owner_id$", s)
        if m:
            owner |= {m[2], f"&{m[2]}->id"}
            continue
        m = re.match(r"DEG_id_tag_update\((.+), ([^,]+)\)$", s)
        if m and m[1] in owner and flags(m[2]):
            out.append(("tag", flags(m[2])))
            continue
        if re.match(r"DEG_relations_tag_update\(\w+\)$", s):
            out.append(("relations", ""))
            continue
        m = re.match(r"WM_main_add_notifier\(([^,]+), (.+)\)$", s)
        if m and flags(m[1]) and (m[2] in owner or m[2] == "nullptr" or (scene and m[2] in (scene, f"&{scene}->id"))):
            who = "None" if m[2] == "nullptr" else "p.owner_id" if m[2] in owner else "r.context.and_then(|c| c.scene)"
            out.append(("notify", f"{flags(m[1])}, {who}"))
            continue
        m = re.match(r"(rna_\w+)\(\w+, \w+, " + re.escape(ptr) + r"\)$", s)
        if m and known.get(m[1]):
            out += known[m[1]]
            continue
        return None
    return out


def main():
    src = sys.argv[1]
    d = os.path.join(src, "source/blender/makesrna/intern")
    wanted = set()
    for n in os.listdir(os.path.join(HERE, "../src/define")):
        t = open(os.path.join(HERE, "../src/define", n), encoding="utf-8").read()
        wanted |= set(re.findall(r'(?:def_property_update|fallback_property_update)\([^;]*Some\("(rna_\w+)"\)\);', t))
    for n in os.listdir(os.path.join(HERE, "../src/runtime")):
        if n != "update.rs":
            wanted -= set(re.findall(r'"(rna_\w+)"', open(os.path.join(HERE, "../src/runtime", n), encoding="utf-8").read()))
    found = {}
    for n in sorted(os.listdir(d)):
        if n.startswith("rna_") and n.endswith(".cc"):
            for name, f in functions(os.path.join(d, n)).items():
                found[name] = (n, *f)
    known = {}
    for _ in range(4):  # functions that call others
        for name, (_, names, statements) in found.items():
            if name not in known:
                c = convert(names, statements, known)
                if c is not None:
                    known[name] = c
    rows, files = [], set()
    for name in sorted(wanted & set(known)):
        body = "".join({"tag": f" tag(r, p, {a})?;", "relations": " r.relations_tag_update();",
                        "notify": f" r.add_notifier({a});"}[k].replace("r.context.and_then(|c| c.scene));", "scene);") for k, a in known[name])
        if "scene);" in body:
            body = " let scene = r.context.and_then(|c| c.scene);" + body
        r, p = (x if re.search(rf"\b{x}\b", body) else "_" for x in "rp")
        rows.append(f'    ("{name}", Func::Update(|{r}, {p}, _| {{{body} Ok(()) }})),\n')
        files.add(found[name][0])
    with open(os.path.join(HERE, "../src/runtime/update.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by crates/makesrna/tools/convert_update.py;
// run it again rather than change this:
%s
//! What changing a property asks for, where that is only to evaluate its ID again and to tell the
//! interface.

use crate::consts;
use rna::{Func, PointerRna, Registry, Res, Rna, RnaError};

fn tag(r: &mut Rna, p: &PointerRna, flags: i32) -> Res<()> {
    r.id_tag_update(p.owner_id.ok_or(RnaError::NoData)?, flags);
    Ok(())
}

#[rustfmt::skip]
#[allow(clippy::unnecessary_wraps)]
static FUNCS: &[(&str, Func)] = &[
%s];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
""" % ("".join(f"// {x}\n" for x in sorted(files)), "".join(rows)))
    print(f"{len(rows)} of {len(wanted)} update callbacks converted")


if __name__ == "__main__":
    main()
