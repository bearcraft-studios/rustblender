# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Collects the names and descriptions node types give their structs when they are registered
(`node_register_type` in blenkernel/intern/node.cc calls RNA_def_struct_ui_text with them).

    py -3 convert_nodes.py BLENDER_SRC CACHE_FILE

Output: ../src/define/node_ui_text.rs
"""

import os
import re
import sys

import cpp
from convert import rust_str

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    src, cache = sys.argv[1:3]
    c = cpp.Constants.load(src, cache)
    rows, files, odd, kinds = {}, set(), [], {}
    base = os.path.join(src, "source/blender")
    for top in ("nodes", "blenkernel/intern", "editors/space_node"):
        for d, _, names in os.walk(os.path.join(base, top)):
            for n in sorted(names):
                if not n.endswith(".cc"):
                    continue
                path = os.path.join(d, n)
                text = cpp.strip_comments(open(path, encoding="utf-8").read())
                if "ui_name = " not in text and "_type_base_custom(ntype" not in text:
                    continue
                # What a macro and a function shared by some types write out.
                text = re.sub(r"TexDef\(\s*\w+, (\"\w+\"), \w+, \w+, (\"[^\"]*\"), (\"\w+\")\);",
                              r"x.idname = \1; _type_base(x, \1 x.ui_name = \2; x.enum_name_legacy = \3; "
                              r"x.nclass = NODE_CLASS_TEXTURE;", text)
                text = re.sub(r"node_type_base_custom\(ntype, (\"\w+\"), (\"[^\"]*\"), (\"\w+\"), (\w+)\);",
                              r"_type_base(ntype, \1 x.ui_name = \2; x.enum_name_legacy = \3; x.nclass = \4;", text)
                idname = None
                # In a file, the last type named before a text is the one it belongs to.
                for m in re.finditer(r"_type_base\(\s*[*&\w.>-]+,\s*\"(\w+)\"|\.idname = \"(\w+)\"|"
                                     r"->idname = \"(\w+)\"|(?:\.|->)ui_(name|description) =\s*((?:\"(?:\\.|[^\"\\])*\"\s*)+);|"
                                     r"(?:\.|->)ui_(name|description) = (?!\")([^;]+);|"
                                     r"(?:\.|->)(enum_name_legacy|nclass|ui_class) = \"?([\w:]+)\"?;", text):
                    if m[1] or m[2] or m[3]:
                        idname = m[1] or m[2] or m[3]
                        if m[1]:
                            kinds.setdefault(idname, {})
                    elif m[8]:
                        kinds.setdefault(idname, {})[m[8]] = m[9]
                    elif m[4]:
                        s = cpp.c_string(re.findall(r'"(?:\\.|[^"\\])*"', m[5]))
                        rows.setdefault(idname, {})[m[4]] = s
                        files.add(os.path.relpath(path, base).replace("\\", "/"))
                    else:
                        odd.append((n, idname, m[7]))
    del c
    with open(os.path.join(HERE, "../src/define/node_ui_text.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2005-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the registration of node types in source/blender/nodes (v5.3.1: the node_*.cc files
// with a `ui_name`) by tools/convert_nodes.py; run it again rather than change this.

//! The name and description of every node type's struct.

use crate::consts;
use rna::BlenderRna;

/// What registering the node types gives their structs (`node_register_type`).
pub fn register_node_ui_texts(brna: &mut BlenderRna) {
    for &(idname, name, description) in NODE_UI_TEXTS {
        if let Some(srna) = brna.struct_find(idname) {
            brna.def_struct_ui_text(srna, name, description);
        }
    }
}

static NODE_UI_TEXTS: &[(&str, &str, &str)] = &[
""")
        for k in sorted(x for x in rows if x):
            f.write(f"    ({rust_str(k)}, {rust_str(rows[k].get('name', ''))}, {rust_str(rows[k].get('description', ''))}),\n")
        f.write("""];

/// `bNodeType::enum_name_legacy` (empty without one) and `nclass` of the types registered in C++;
/// no class where a function tells it (`ui_class`).
pub static NODE_KINDS: &[(&str, &str, Option<i32>)] = &[
""")
        for k in sorted(x for x in kinds if x):
            v = kinds[k]
            nclass = "None" if "ui_class" in v else f"Some(consts::{v.get('nclass', 'NODE_CLASS_CONVERTER')})"
            f.write(f"    ({rust_str(k)}, {rust_str(v.get('enum_name_legacy', ''))}, {nclass}),\n")
        f.write("];\n")
    print(f"{len(rows)} node types in {len(files)} files")
    for x in odd:
        print("  ", *x)


if __name__ == "__main__":
    main()
