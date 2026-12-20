# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Make crates/dna/src/defaults.rs: the values the members of new DNA structs start with.

The original gives them as initializers in the structs of source/blender/makesdna/DNA_*.h
(`float zoom = 1.0f;`), so that `MEM_new<SpaceNode>()` makes a struct ready for use. This reads them
from there (v5.3.1) and writes one `DnaDefault` per struct that has any, for the structs and member
types of crates/dna/src/generated.rs. Run again after changing either:

    py -3 -I tools/make_dna_defaults.py PATH_TO_BLENDER_SRC [--check]

It ends with an error when an initializer is one it cannot work out.
"""

import glob
import importlib.util
import math
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DNA = os.path.join(HERE, "..", "crates", "dna", "src")
FLT_MAX = 3.4028234663852886e38
UNITS = {"_DNA_DEFAULT_UNIT_M4": "{{1, 0, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}}",
         "_DNA_DEFAULT_UNIT_QT": "{1, 0, 0, 0}"}
KEYWORDS = {"type", "use", "in", "ref", "mod", "loop", "move", "match", "where", "self"}


def enums_tool():
    spec = importlib.util.spec_from_file_location("enums", os.path.join(HERE, "make_versioning_enums.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def clean(text):
    """Without comments, and without what only C++ code sees (functions, constructors)."""
    # A path as a string (`"//"`) is no comment.
    text = re.sub(r'"(?:[^"\\\n]|\\.)*"|/\*.*?\*/|//[^\n]*', lambda m: m.group(0) if m.group(0)[0] == '"' else " ",
                  text, flags=re.S)
    out, stack = [], []
    for line in text.replace("\\\n", " ").split("\n"):
        directive = re.match(r"\s*#\s*(\w+)\s*(.*)", line)
        if not directive:
            if all(stack):
                out.append(line)
            continue
        word, rest = directive.groups()
        if word in ("if", "ifdef", "ifndef"):
            stack.append(not (word == "ifdef" and rest.startswith("__cplusplus")))
        elif word == "else" and stack:
            stack[-1] = not stack[-1]
        elif word == "endif" and stack:
            stack.pop()
    return "\n".join(out)


def split(text, separator):
    """Parts of `text` between separators outside all brackets."""
    parts, depth, part, quoted = [], 0, "", False
    for c in text:
        if c == '"':
            quoted = not quoted
        if not quoted:
            depth += (c in "({[") - (c in ")}]")
            if c == separator and depth == 0:
                parts.append(part)
                part = ""
                continue
        part += c
    return parts + [part]


def initializers(text):
    """{struct: [(member, initializer)]} of a header."""
    found = {}
    for m in re.finditer(r"\bstruct\s+(?:alignas\(\w+\)\s*)?(\w+)\s*\{", text):
        depth, i = 1, m.end()
        while depth and i < len(text):
            depth += (text[i] == "{") - (text[i] == "}")
            i += 1
        members = []
        for statement in split(text[m.end():i - 1], ";"):
            statement = re.sub(r"DNA_DEPRECATED(_ALLOW)?|\bstruct\s+(?=\w+\s)|\balignas\(\d+\)", " ", statement).strip()
            if "=" not in statement or statement.startswith(("struct", "enum", "DNA_DEFINE", "static", "constexpr")):
                continue
            # `float a = 1.0f, b = 2.0f`: the type belongs to the first one.
            for declared in split(statement, ","):
                if "=" not in declared:
                    continue
                name, value = declared.split("=", 1)
                name = re.search(r"(\w+)\s*((?:\[[^]]*\]\s*)*)$", name.strip())
                if name and "(" not in declared.split("=", 1)[0]:
                    members.append((name.group(1), value.strip()))
        found[m.group(1)] = members
    return found


def rust_structs(path):
    """{struct: {member: type}} of generated.rs."""
    structs = {}
    with open(path, encoding="utf-8") as f:
        text = f.read()
    for m in re.finditer(r"^pub struct (\w+) \{\n(.*?)^\}", text, re.M | re.S):
        fields = re.findall(r"^    pub (?:r#)?(\w+): ([^\n]+),$", m.group(2), re.M)
        structs[m.group(1)] = dict(fields)
    return structs


class Unknown(Exception):
    pass


class Maker:
    def __init__(self, table, evaluate, structs, defaults):
        self.table, self.evaluate, self.structs, self.defaults = table, evaluate, structs, defaults
        self.has = {}

    def number(self, text):
        """The value of a C++ expression."""
        text = re.sub(r"static_cast<[\w:]+>|\b\w+::(?=\w)", "", " ".join(text.split()))
        if re.fullmatch(r"\w+\s*\{\s*\}", text):
            return 0

        def word(m):
            w = m.group(0)
            if re.match(r"0[xX]", w):
                return re.sub(r"[uUlL]+$", "", w)
            if w[0].isdigit() or (w[0] == "." and len(w) > 1):
                return re.sub(r"[fFuUlL]+$", "", w)
            known = {"M_PI": math.pi, "M_PI_2": math.pi / 2, "M_PI_4": math.pi / 4, "M_SQRT2": math.sqrt(2.0),
                     "M_SQRT1_3": math.sqrt(1.0 / 3.0), "R_BAKE_PASS_FILTER_ALL": -1, "ID_MC": ord("M") | ord("C") << 8, "BONE_INDEX_UNKNOWN": -1,
                     "INFINITY": math.inf, "FLT_MAX": FLT_MAX, "true": 1, "false": 0,
                     "INT_MAX": 2147483647, "INT_MIN": -2147483648}
            if w in known:
                return repr(known[w]) if w != "INFINITY" else "inf"
            if w in ("DEG2RADF", "DEG2RAD", "float", "int", "short", "char"):
                return {"DEG2RADF": "rad", "DEG2RAD": "rad"}.get(w, "same")
            v = self.evaluate(self.table, w)
            if v is None:
                # `eFlag(1 << 2)`: a cast, when a bracket follows.
                return "same"
            return "(%r)" % v

        code = re.sub(r"0[xX][0-9a-fA-F]+[uUlL]*|\d*\.?\d+(?:[eE][-+]?\d+)?[fFuUlL]*\b|\d+\.(?![\w.])[fF]?|[A-Za-z_]\w*", word, text)
        try:
            value = eval(code, {"__builtins__": {}}, {"rad": math.radians, "same": lambda v: v, "inf": math.inf})
        except Exception as e:  # noqa: BLE001
            raise Unknown("%s (%s)" % (text, e)) from e
        if not isinstance(value, (int, float)):
            raise Unknown(text)
        return value

    def scalar(self, kind, text):
        """A number as a Rust literal of its type, None for zero."""
        v = self.number(text)
        if v == 0:
            return None
        if kind in ("f32", "f64"):
            if math.isinf(v):
                return "%s::INFINITY" % kind if v > 0 else "%s::NEG_INFINITY" % kind
            if kind == "f32":
                # As C++: the literal rounded to a float (a double where it has no `f`, rounded after).
                v = struct.unpack("<f", struct.pack("<f", v))[0]
                # In as few digits as tell it from its neighbours.
                for digits in range(1, 10):
                    short = float("%.*g" % (digits, v))
                    if abs(short) <= FLT_MAX and struct.unpack("<f", struct.pack("<f", short))[0] == v:
                        v = short
                        break
            return repr(float(v))
        bits = int(kind[1:])
        v = int(v) & ((1 << bits) - 1)
        if kind[0] == "i" and v >> (bits - 1):
            v -= 1 << bits
        return str(v)

    def statements(self, place, kind, text):
        """The assignments that give the member at `place`, of Rust type `kind`, its value."""
        text = UNITS.get(text.strip(), text.strip())
        if text in ("{}", "nullptr", "NULL", "{nullptr, nullptr}") or kind in ("Ptr", "ListBase"):
            return []
        array = re.fullmatch(r"\[(.+); (\d+)\]", kind)
        if text.startswith('"'):
            value = text.strip('"')
            return ["set_str(&mut %s, %s);" % (place, '"%s"' % value)] if value else []
        if array:
            inner, count = array.group(1), int(array.group(2))
            if not text.startswith("{"):
                raise Unknown("%s: %s = %s" % (place, kind, text))
            items = [t for t in split(text[1:-1], ",") if t.strip()]
            if re.match(r"[fiu]\d+$", inner):
                values = [self.scalar(inner, t) for t in items] + [None] * (count - len(items))
                if not any(values):
                    return []
                zero = "0.0" if inner[0] == "f" else "0"
                values = [v or zero for v in values]
                if len(set(values)) == 1:
                    return ["%s = [%s; %d];" % (place, values[0], count)]
                return ["%s = [%s];" % (place, ", ".join(values))]
            out = []
            for k, t in enumerate(items):
                out += self.statements("%s[%d]" % (place, k), inner, t)
            return out
        if re.match(r"[fiu]\d+$", kind):
            if text.startswith("{"):
                text = text[1:-1] or "0"
            v = self.scalar(kind, text)
            return ["%s = %s;" % (place, v)] if v else []
        if kind in self.structs:
            # `{a, b}`: the members in order.
            if not text.startswith("{"):
                if re.fullmatch(r"\w+\s*(\(\s*\)|\{\s*\})", text):
                    return []
                raise Unknown("%s: %s = %s" % (place, kind, text))
            out = []
            items = [t for t in split(text[1:-1], ",") if t.strip()]
            for (name, member), t in zip(self.structs[kind].items(), items):
                out += self.statements("%s.%s" % (place, rust(name)), member, t)
            return out
        raise Unknown("%s: %s = %s" % (place, kind, text))

    def has_default(self, name):
        """Whether a new one is not all zeros."""
        if name not in self.has:
            self.has[name] = False
            self.has[name] = bool(self.body(name))
        return self.has[name]

    def body(self, name):
        out = []
        fields = self.structs[name]
        values = dict(self.defaults.get(name, []))
        for member, kind in fields.items():
            place = "s.%s" % rust(member)
            element = re.fullmatch(r"\[(\w+); \d+\]", kind)
            if kind in self.structs and self.has_default(kind):
                out.append("%s = %s::dna_default();" % (place, kind))
            elif element and element.group(1) in self.structs and self.has_default(element.group(1)):
                out.append("%s = core::array::from_fn(|_| %s::dna_default());" % (place, element.group(1)))
            if member in values:
                out += self.statements(place, kind, values[member])
        return out


def rust(name):
    return "r#" + name if name in KEYWORDS else name


def main():
    sys.setrecursionlimit(10000)
    src = sys.argv[1]
    enums = enums_tool()
    table, defaults = {}, {}
    for path in enums.headers(src):
        with open(path, encoding="utf-8", errors="replace") as f:
            text = f.read()
        for name, expression, _ in enums.names_of(text):
            table.setdefault(name, (expression, os.path.basename(path)))
    for path in sorted(glob.glob(os.path.join(src, "source", "blender", "makesdna", "DNA_*.h"))):
        with open(path, encoding="utf-8") as f:
            defaults.update(initializers(clean(f.read())))
    structs = rust_structs(os.path.join(DNA, "generated.rs"))
    maker = Maker(table, enums.evaluate, structs, defaults)
    out = ["// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.",
           "// SPDX-FileCopyrightText: 2026 BlenderCraft authors", "//",
           "// SPDX-License-Identifier: GPL-2.0-or-later", "//",
           "// Made by tools/make_dna_defaults.py from source/blender/makesdna/DNA_*.h (v5.3.1); don't edit.", "",
           "//! The values the members of new structs start with (the initializers in the original's structs).",
           "//! Members without one are zero.", "",
           "use super::*;", ""]
    failed, zeros, count = [], [], 0
    for name in structs:
        try:
            body = maker.body(name)
        except Unknown as e:
            failed.append("%s: %s" % (name, e))
            continue
        if not body:
            zeros.append(name)
            continue
        count += 1
        out += ["impl DnaDefault for %s {" % name, "    fn dna_default() -> Self {",
                "        let mut s = Self::zeroed();"]
        out += ["        " + line for line in body] + ["        s", "    }", "}", ""]
    if failed:
        sys.exit("not understood:\n  " + "\n  ".join(failed))
    out += ["// All zeros."] + ["impl DnaDefault for %s {}" % name for name in zeros] + [""]
    text = "\n".join(out)
    target = os.path.join(DNA, "defaults.rs")
    old = open(target, encoding="utf-8").read() if os.path.exists(target) else ""
    if "--check" in sys.argv:
        sys.exit(0 if old == text else "crates/dna/src/defaults.rs is not up to date")
    with open(target, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("%d of %d structs start with something" % (count, len(structs)))


if __name__ == "__main__":
    main()
