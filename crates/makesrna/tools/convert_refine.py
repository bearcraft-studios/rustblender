# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Converts the callbacks that pick a struct's type from one of its members, those that say
where its ID properties are, and the simple ones that give its path, to Rust.

    py -3 convert_refine.py BLENDER_SRC CACHE_FILE

Output: ../src/runtime/refine.rs. Only functions of exactly these shapes are converted; the
others are listed and stay to be ported by hand.
"""

import os
import re
import sys

import cpp
import dna_defaults

HERE = os.path.dirname(os.path.abspath(__file__))
DECLARATION = (r"^(?:const )?(?:(\w+)|auto) (?:\*|&)\s*(\w+) = (?:static_cast<(?:const )?(\w+) \*>\(\w+->data\)|"
               r"\w+->data_as<(\w+)>\(\));")


# All a switch may hold to be converted.
CASES = r"case ([\w:]+): ?\{?|default: ?\{?|return RNA_(\w+);|return nullptr;"


def functions(path):
    """{name: body on one line} of a file's runtime half."""
    text, _ = cpp.preprocess(open(path, encoding="utf-8").read(), cpp.DEFINES | {"RNA_RUNTIME"})
    out, lines, i = {}, text.split("\n"), 0
    while i < len(lines):
        m = re.match(r"^[A-Za-z].*?\b(rna_\w+)\((?:const )?PointerRNA \*\s*\w*\s*\)$", lines[i])
        if m and i + 1 < len(lines) and lines[i + 1].startswith("{"):
            j = next(j for j in range(i + 1, len(lines)) if lines[j].startswith("}"))
            out[m[1]] = " ".join(" ".join(lines[i + 2:j]).split())
            i = j
        i += 1
    return out


def rust_field(f):
    return "r#" + f if f in ("type", "use", "ref", "mod", "loop", "move", "in") else f


def main():
    src, cache = sys.argv[1:3]
    c = cpp.Constants.load(src, cache)
    d = os.path.join(src, "source/blender/makesrna/intern")
    dna = dna_defaults.Defaults(src, c)
    in_dna = {dna.struct_alias.get(s, s) for s in dna.order}
    wanted = set()
    for n in os.listdir(os.path.join(HERE, "../src/define")):
        t = open(os.path.join(HERE, "../src/define", n), encoding="utf-8").read()
        wanted |= set(re.findall(r'def_struct_(?:refine_func|idprops_func|system_idprops_func|path_func)\(srna, Some\("(\w+)"', t))
    have = set()
    for n in os.listdir(os.path.join(HERE, "../src/runtime")):
        if n != "refine.rs":
            have |= set(re.findall(r'"(rna_\w+)"', open(os.path.join(HERE, "../src/runtime", n), encoding="utf-8").read()))
    body, rows, left, files = "", [], [], set()
    for n in sorted(os.listdir(d)):
        if not (n.startswith("rna_") and n.endswith(".cc")):
            continue
        for name, b in functions(os.path.join(d, n)).items():
            if name not in wanted or name in have:
                continue
            m = re.match(DECLARATION, b)
            ty = m and (m[1] or m[3] or m[4])
            ty = ty if ty in in_dna else None
            rest = b[m.end():].strip() if m else b
            prop = re.match(r"return &" + (m[2] if m else "x") + r"->(\w+);$", rest)
            group = re.search(r"return reinterpret_cast<IDProperty \*\*>\(&ptr->data\);$", b)
            case = re.match(r"switch \((?:\w+(?:::\w+)*\()?(\w+)->(\w+)\)?\) \{(.*)\}(?: return (?:RNA_(\w+)|nullptr);)?$",
                            re.sub(r"BLI_assert\w*\([^)]*\);|break;", "", rest).strip())
            fixed = re.match(r'return "([^"]*)";$', b)
            named = re.match(r"(?:char (\w+)\[sizeof\(\w+->(\w+)\) \* 2\]; BLI_str_escape\(\1, \w+->\2, sizeof\(\1\)\); )?"
                             r'return fmt::format\("((?:[^"\\]|\\.)*)", (?:\1|BLI_str_escape\(\w+->(\w+)\))\);$', rest)
            if fixed:
                rows.append((name, "StructPath", '|_, _| Ok(Some("%s".into()))' % fixed[1]))
            elif named and ty:
                before, after = named[3].split("{}")
                rows.append((name, "StructPath", '|r, p| named(r, p, |d: &dna::%s| &d.%s, "%s", "%s")' % (
                    ty, rust_field(named[2] or named[4]), before, after)))
            elif group:
                rows.append((name, "IdProperties", "|_, p| Ok(IdPropsAt::Group(p.dna()?))"))
            elif prop and ty:
                rows.append((name, "IdProperties", "|_, p| at(p, offset_of!(dna::%s, %s))" % (ty, rust_field(prop[1]))))
            elif case and ty and case[1] == m[2] and not re.sub(CASES + r"|[{}\s]", "", case[3]):
                arms, default, labels = [], case[4], []
                for x in re.finditer(CASES, case[3]):
                    if x[1]:
                        labels.append(x[1])
                    elif x[0].startswith("default"):
                        labels.append("_")
                    else:
                        if "_" in labels:
                            default = x[2]
                        elif x[2]:
                            arms.append((labels, x[2]))
                        labels = []
                if default is None:
                    default = "UnknownType"
                text = f"fn {name}(r: &Rna, p: &PointerRna) -> Res<StructId> {{\n"
                text += f"    let data: &dna::{ty} = r.dna(p)?;\n"
                text += f"    let name = match data.{rust_field(case[2])} as i32 {{\n"
                for labels, to in arms:
                    names = []
                    for x in labels:
                        e = c.find(x, ["blender"])
                        q = re.sub(r"^blender::", "", e[0]) if e else x
                        names.append("consts::" + q)
                    text += f"        {' | '.join(names)} => \"{to}\",\n"
                text += f"        _ => \"{default}\",\n    }};\n    of_name(r, name)\n}}\n\n"
                body += text
                rows.append((name, "StructRefine", name))
            else:
                left.append((n, name))
                continue
            files.add(n)
    with open(os.path.join(HERE, "../src/runtime/refine.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by tools/convert_refine.py;
// run it again rather than change this:
%s
//! The type of data whose struct has many, told by one of its members; where data keeps its ID
//! properties; and the path of data found by name.

#![allow(non_snake_case)]

use super::of_name;
use crate::consts;
use rna::{Func, IdPropsAt, PointerRna, Registry, Res, Rna, StructId, str_escape};
use std::mem::offset_of;

fn at(p: &PointerRna, offset: usize) -> Res<IdPropsAt> {
    Ok(IdPropsAt::Pointer(p.dna()?.offset(offset)))
}

/// A path with the data's own name between quotes.
fn named<T: dna::DnaStruct>(
    r: &Rna,
    p: &PointerRna,
    name: fn(&T) -> &[u8],
    before: &str,
    after: &str,
) -> Res<Option<String>> {
    Ok(Some(format!("{before}{}{after}", str_escape(&dna::str_of(name(r.dna(p)?))))))
}

%s#[rustfmt::skip]
static FUNCS: &[(&str, Func)] = &[
%s];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
""" % ("".join(f"// {x}\n" for x in sorted(files)), body,
       "".join(f'    ("{a}", Func::{b}({x})),\n' for a, b, x in rows)))
    print(f"{len(rows)} converted; by hand:")
    for x in left:
        if not x[1].endswith("_path"):
            print("  ", *x)
    print(sum(x[1].endswith("_path") for x in left), "paths by hand")


if __name__ == "__main__":
    main()
