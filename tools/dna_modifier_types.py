# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes the flags and the settings of new modifiers from `DNA_modifier_types.h` as Rust.

    py -3 tools/dna_modifier_types.py "<blender-src>/source/blender/makesdna/DNA_modifier_types.h" crates/dna/src/generated.rs crates/modifiers/src/dna_modifier_types.rs
"""

import math
import pathlib
import re
import struct
import subprocess
import sys

ANGLES = {"PI": math.pi, "TAU": math.tau, "FRAC_PI_2": math.pi / 2, "FRAC_PI_4": math.pi / 4, "FRAC_PI_6": math.pi / 6}

TYPES = {
    "short": "i16", "int": "i32", "int32_t": "i32", "uint32_t": "u32", "int8_t": "i8", "uint8_t": "u8",
    "char": "i8", "int16_t": "i16", "uint16_t": "u16", "unsigned int": "u32", "uchar": "u8", "ushort": "u16", "uint": "u32", "unsigned char": "u8", "unsigned short": "u16", "int64_t": "i64",
}

HEAD = '''// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_modifier_types.h (v5.3.1) by tools/dna_modifier_types.py: don't edit.

//! The flags and choices of the modifiers, and the settings a new one has.

#![allow(non_upper_case_globals)]

use dna::*;

/// A struct with the values a new one has (`DNA_struct_default_get`).
pub trait DnaDefault {
    #[must_use]
    fn new() -> Self;
}
'''


def strip(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    text = re.sub(r"//[^\n]*", "", text)
    # What old files used is left out.
    text = re.sub(r"#\s*ifdef DNA_DEPRECATED_ALLOW\n.*?#\s*endif\n", "", text, flags=re.S)
    return text


def members(body):
    """The members that have a value, some of them several in one statement."""
    for statement in body.split(";"):
        # Commas outside braces and parentheses.
        for part in re.split(r",(?![^{(]*[})])", statement):
            found = re.search(r"(\w+)(?:\[\w+\])*\s*=\s*(.+)$", part.strip(), re.S)
            if found:
                yield found.group(1), found.group(2)


def main(header, generated, out):
    folder = pathlib.Path(header).parent
    text = "\n".join(strip((folder / f).read_text(encoding="utf-8")) for f in ("DNA_modifier_enums.h", pathlib.Path(header).name))
    rust = open(generated, encoding="utf-8").read()
    names, lines = {}, []

    def value(expr):
        expr = re.sub(r"DEG2RADF?\(([^)]*)\)", lambda m: repr(math.radians(float(m.group(1).rstrip("f")))), expr)
        expr = re.sub(r"(?<![\w.])(\d+(?:\.\d*)?(?:e-?\d+)?)f\b", r"\1", expr)
        expr = re.sub(r"(\d)u\b", r"\1", expr)
        expr = re.sub(r"static_cast<\w+>|\w+::(?=\w)", "", expr)
        expr = expr.replace("true", "True").replace("false", "False").replace("||", " or ").replace("&&", " and ")
        return eval(expr, {"__builtins__": {}, "M_PI": math.pi}, names)

    # Choices of other headers that settings here start with.
    for other in folder.glob("DNA_*.h"):
        for name, expr in re.findall(r"^\s*(\w+) = ([^,\n]+),", strip(other.read_text(encoding="utf-8")), re.M):
            try:
                names[name] = int(value(expr))
            except (NameError, SyntaxError, AttributeError, TypeError, ValueError):
                continue
    for m in re.finditer(r"enum (\w*)\s*(?::\s*([\w ]+?))?\s*\{(.*?)\};", text, re.S):
        kind = TYPES[m.group(2) or "int"]
        at = -1
        items = []
        for item in m.group(3).split(","):
            item = " ".join(l for l in item.split("\n") if not l.strip().startswith("#")).strip()
            if not item:
                continue
            name, _, expr = item.partition("=")
            name = name.strip()
            at = int(value(expr.strip())) if expr else at + 1
            names[name] = at
            # The highest bit of a signed type.
            signed = at - (1 << int(kind[1:])) if kind[0] == "i" and at >= 1 << (int(kind[1:]) - 1) else at
            items.append(f"pub const {name}: {kind} = {signed};")
        if items:
            lines += [f"\n// `{m.group(1)}`."] + items

    for m in re.finditer(r"struct (\w+) \{(.*?)\n\};", text, re.S):
        name = m.group(1)
        body = re.search(r"pub struct %s \{(.*?)\n\}" % re.escape(name), rust, re.S)
        # Grease Pencil's modifiers aren't for meshes.
        if not body or name.startswith("GreasePencil"):
            continue
        fields = dict(re.findall(r"pub (?:r#)?(\w+): ([^\n]+),", body.group(1)))
        sets = []
        for field, expr in members(m.group(2)):
            expr = " ".join(expr.split())
            kind = fields.get(field)
            if kind is None:
                raise SystemExit(f"{name}.{field}: no such member")
            if not expr.strip("{}, ").replace("nullptr", "").strip(", ") or kind == "Ptr":
                continue

            def literal(e, kind):
                v = value(e)
                if kind.startswith("f"):
                    for name, c in ANGLES.items():
                        if abs(v - c) < 1e-6:
                            return f"std::f32::consts::{name}"
                    # As few digits as give the same 32 bits.
                    bits = struct.pack("<f", v)
                    return repr(next(x for n in range(1, 10) if struct.pack("<f", x := float(f"%.{n}g" % v)) == bits))
                return str(int(v))

            if expr == "_DNA_DEFAULT_UNIT_M4":
                sets.append(f"d.{field} = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];")
                continue
            array = re.fullmatch(r"\[(\w+); (\w+)\]", kind)
            if expr.startswith("{"):
                items = [e.strip() for e in expr.strip("{}").split(",") if e.strip()]
                if not array:
                    raise SystemExit(f"{name}.{field}: {expr} for {kind}")
                new = [literal(e, array.group(1)) for e in items]
                if set(new) <= {"0", "0.0"}:
                    continue
                new += ["0.0" if array.group(1).startswith("f") else "0"] * (int(array.group(2)) - len(new))
                new = "[" + ", ".join(new) + "]"
            elif expr.startswith('"'):
                if expr == '""':
                    continue
                sets.append(f"dna::set_str(&mut d.{field}, {expr});")
                continue
            else:
                try:
                    new = literal(expr, kind)
                except Exception as e:
                    raise SystemExit(f"{name}.{field} = {expr}: {e}")
                if new in ("0", "0.0"):
                    continue
            field = "r#type" if field == "type" else field
            sets.append(f"d.{field} = {new};")
        mut = "let mut d: Self" if sets else "let d: Self"
        lines.append(
            f"\nimpl DnaDefault for {name} {{\n    fn new() -> Self {{\n        {mut} = bytemuck::Zeroable::zeroed();\n        "
            + "\n        ".join([*sets, "d"])
            + "\n    }\n}"
        )
    open(out, "w", encoding="utf-8", newline="\n").write(HEAD + "\n".join(lines) + "\n")
    subprocess.run(["rustfmt", "--edition", "2024", "--config", "max_width=120", out], check=True)


if __name__ == "__main__":
    main(*sys.argv[1:4])
