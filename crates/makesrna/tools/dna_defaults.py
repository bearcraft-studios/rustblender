# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes the default values of every DNA struct and the members' names in the code.

    py -3 dna_defaults.py BLENDER_SRC CACHE_FILE

Output: ../../rna/src/dna_defaults.bin, ../../rna/src/dna_renames.rs

The original's build lets the C++ compiler make one instance of every struct and points RNA's
defaults at its members (write_rna_defaults of makesdna.cc). Here the initialisers of the DNA
headers (and the default theme) are evaluated into the same bytes.

dna_defaults.bin: for every struct with a default other than zero, u16 SDNA struct index, u32
count, then per run of bytes: u32 offset, u16 length, the bytes. All little-endian.
"""

import os
import re
import struct
import sys

import cpp

HERE = os.path.dirname(os.path.abspath(__file__))


def load_sdna(path):
    """(types, type sizes, [(type, size, [(type, full member name)])]) of an SDNA block."""
    d = open(path, "rb").read()
    pos = 8

    def u32():
        nonlocal pos
        pos += 4
        return struct.unpack_from("<I", d, pos - 4)[0]

    def strings(n):
        nonlocal pos
        out = []
        for _ in range(n):
            j = d.index(b"\0", pos)
            out.append(d[pos:j].decode())
            pos = j + 1
        pos = (pos + 3) & ~3
        return out

    names = strings(u32())
    pos += 4
    types = strings(u32())
    pos += 4
    sizes = struct.unpack_from(f"<{len(types)}H", d, pos)
    pos = (pos + 2 * len(types) + 3) & ~3
    pos += 4
    structs = []
    for _ in range(u32()):
        t, c = struct.unpack_from("<HH", d, pos)
        pos += 4
        m = [struct.unpack_from("<HH", d, pos + 4 * k) for k in range(c)]
        pos += 4 * c
        structs.append((types[t], sizes[t], [(types[a], names[b]) for a, b in m]))
    return types, dict(zip(types, sizes)), structs


def member_id(full):
    return re.search(r"[A-Za-z_]\w*", full)[0]


def array_len(full):
    n = 1
    for x in re.findall(r"\[(\d+)\]", full):
        n *= int(x)
    return n


PACK = {"char": "b", "uchar": "B", "int8_t": "b", "bool": "?", "short": "h", "ushort": "H", "int": "i", "long": "i",
        "ulong": "I", "float": "f", "double": "d", "int64_t": "q", "uint64_t": "Q"}


class Defaults:
    def __init__(self, src, constants):
        self.src, self.c = src, constants
        _, self.sizes, structs = load_sdna(os.path.join(HERE, "../../dna/src/sdna.bin"))
        self.order = [s[0] for s in structs]
        self.renames()
        self.layout = {}
        for name, size, members in structs:
            off, out = 0, []
            for ty, full in members:
                ptr = full.startswith("*") or full.startswith("(")
                elem = 8 if ptr else self.sizes[ty]
                out.append((member_id(full), ty, ptr, full, off, elem))
                off += elem * array_len(full)
            self.layout[name] = (size, out)
        self.inits = {}
        self.scope = {}
        self.unknown = []
        d = os.path.join(src, "source/blender/makesdna")
        for n in sorted(os.listdir(d)):
            if n.startswith("DNA_") and n.endswith((".h", ".hh")):
                self.read(os.path.join(d, n))
        self.done = {}
        constants.member_size = self.member_size

    def renames(self):
        p = os.path.join(self.src, "source/blender/makesdna/intern/dna_rename_defs.h")
        text = cpp.strip_comments(open(p, encoding="utf-8").read())
        self.struct_static = {b: a for a, b in re.findall(r"^DNA_STRUCT_RENAME\((\w+), (\w+)\)", text, re.M)}
        self.struct_alias = {a: b for b, a in self.struct_static.items()}
        self.member_static = {}
        for s, a, b in re.findall(r"^DNA_STRUCT_RENAME_MEMBER\((\w+), (\w+), (\w+)\)", text, re.M):
            self.member_static[(self.struct_static.get(s, s), b)] = a

    def member_size(self, st, member):
        st = self.struct_static.get(st, st)
        member = self.member_static.get((st, member), member)
        for name, _, _, full, _, elem in self.layout.get(st, (0, []))[1]:
            if name == member:
                return elem * array_len(full)
        raise cpp.Unknown(f"sizeof {st}::{member}")

    def read(self, path):
        defs = cpp.DEFINES | {"DNA_DEPRECATED_ALLOW"}
        text, _ = cpp.preprocess(open(path, encoding="utf-8").read(), defs)
        text = re.sub(r"^\s*DNA_DEFINE_CXX_METHODS\(\w+\)", "", text, flags=re.M)
        toks = cpp.tokenize("\n".join("" if x.startswith("#") else x for x in text.split("\n")))
        i, stack = 0, []
        while i < len(toks):
            t = toks[i].text
            if t == "namespace":
                name = []
                i += 1
                while toks[i].text not in ("{", ";"):
                    if toks[i].kind == "id":
                        name.append(toks[i].text)
                    i += 1
                if toks[i].text == "{":
                    stack.append("::".join(name))
            elif t == "struct" and toks[i + 1].kind == "id" and toks[i + 2].text in ("{", ":"):
                name = toks[i + 1].text
                while toks[i].text != "{":
                    i += 1
                i = self.body(toks, i + 1, name, [s for s in stack if s])
                continue
            elif t == "{":
                stack.append("")
            elif t == "}" and stack:
                stack.pop()
            i += 1

    def body(self, toks, i, name, scope):
        """The initialisers of one struct's members; methods and nested types are skipped."""
        inits, start, depth = {}, i, 0
        if name in self.order or name in self.struct_static:
            self.inits[self.struct_static.get(name, name)] = inits
            self.scope[self.struct_static.get(name, name)] = [*scope, name]
        while True:
            t = toks[i]
            if t.kind == "op" and t.text in "({[":
                depth += 1
            elif t.kind == "op" and t.text in ")]}":
                if depth == 0:
                    return i + 1
                depth -= 1
                if depth == 0 and t.text == "}":
                    # A method's body, or an initialiser when the declaration goes on.
                    if toks[i + 1].text not in (";", ",") and not any(
                            x.text == "=" for x in toks[start:i] if x.kind == "op"):
                        start = i + 1
            elif t.text == ";" and depth == 0:
                self.declaration(toks[start:i], inits)
                start = i + 1
            i += 1

    @staticmethod
    def declaration(toks, inits):
        if not toks or toks[0].text in ("using", "friend", "static", "typedef", "enum", "union"):
            return
        depth, part, parts = 0, [], []
        for t in toks:
            if t.kind == "op":
                # Angle brackets count only in the type, before any `=`.
                if t.text in "({[" or (t.text == "<" and not any(x.text == "=" for x in part)):
                    depth += 1
                elif t.text in ")]}" or (t.text == ">" and depth and not any(x.text == "=" for x in part)):
                    depth -= 1
                elif t.text == "," and depth == 0:
                    parts.append(part)
                    part = []
                    continue
            part.append(t)
        parts.append(part)
        for p in parts:
            eq = next((k for k, t in enumerate(p) if t.text == "="), None)
            if eq is None:
                # `Type name{...};`
                if p and p[-1].text == "}" and len(p) > 2:
                    eq = next(k for k, t in enumerate(p) if t.text == "{")
                    ids = [t.text for t in p[:eq] if t.kind == "id"]
                    inits[ids[-1]] = p[eq:]
                continue
            # The member's name is the last identifier before its array sizes.
            d, name = 0, None
            for t in p[:eq]:
                if t.text == "[":
                    d += 1
                elif t.text == "]":
                    d -= 1
                elif d == 0 and t.kind == "id":
                    if name and t.text in ("const", "noexcept"):
                        continue
                    name = t.text
                    if any(x.text == "*" and x is p[1] for x in p[:2]) and p[0].text == "(":
                        break
            if any(t.text == "(" for t in p[:eq]):  # void (*name)(...) = ...
                k = next(k for k, t in enumerate(p[:eq]) if t.text == "(")
                ids = [t.text for t in p[k:eq] if t.kind == "id"]
                name = ids[0] if ids else None
            if name:
                inits[name] = p[eq + 1:]

    def parse(self, toks):
        mac = {k: v for k, v in self.c.function_macros(toks).items() if k not in ("DEG2RADF", "DEG2RAD")}
        for t in toks:
            if t.kind == "id" and t.text.startswith("_DNA_DEFAULT") and t.text in self.c.macros:
                params, body, _ = self.c.macros[t.text][0]
                mac[t.text] = (params, cpp.tokenize(body))
        return cpp.Parser(cpp.expand(toks, mac)).init()

    def default(self, name):
        """The bytes of a default-constructed struct (by its SDNA name)."""
        if name in self.done:
            return self.done[name]
        size, members = self.layout[name]
        data = bytearray(size)
        inits = self.inits.get(name, {})
        alias = {self.member_static.get((name, a), a): a for a in inits}
        for m in members:
            mname, ty, ptr, full, off, elem = m
            if not ptr and ty in self.layout:
                base = self.default(ty)
                for k in range(array_len(full)):
                    data[off + k * elem:off + (k + 1) * elem] = base
            if mname in alias:
                self.fill(data, m, self.parse(inits[alias[mname]]), name)
        self.done[name] = bytes(data)
        return self.done[name]

    def fill(self, data, member, e, owner):
        mname, ty, ptr, full, off, elem = member
        n = array_len(full)
        if ptr:
            return
        if ty in self.layout:
            items = e[1] if e[0] == "init" else e[2] if e[0] == "construct" else None
            if items is None:
                self.unknown.append((owner, mname, str(e)[:80]))
                return
            if n > 1 and items and items[0][0] == "init":
                for k, x in enumerate(items):
                    self.aggregate(data, off + k * elem, ty, x[1])
            else:
                self.aggregate(data, off, ty, items)
            return
        if ty not in PACK:
            return
        if e[0] == "str" or (e[0] == "name" and ty == "char" and n > 1):
            s = (cpp.c_string(e[1]) if e[0] == "str" else self.c.value(e[1], self.scope.get(owner, ()))).encode()
            data[off:off + len(s)] = s
            return
        flat = []

        def walk(x):
            if x[0] == "init" or (x[0] == "construct" and len(x[2]) > 1):
                for y in x[1] if x[0] == "init" else x[2]:
                    walk(y)
            elif x[0] == "at":
                i = self.c.eval(x[1])
                flat.extend([0] * (i + 1 - len(flat)))
                flat[i] = self.c.eval(x[2], self.scope.get(owner, ()))
            elif x[0] == "name" and x[1] in self.c.macros and "{" in self.c.macros[x[1]][0][1]:
                walk(self.parse(cpp.tokenize(self.c.macros[x[1]][0][1])))
            else:
                flat.append(self.c.eval(x, self.scope.get(owner, ())))
        try:
            walk(e)
        except cpp.Unknown as err:
            self.unknown.append((owner, mname, str(err)))
            return
        for k, v in enumerate(flat[:n]):
            f = PACK[ty]
            if f in "bBhHiIqQ":
                bits = 8 * elem
                v = int(v or 0) & ((1 << bits) - 1)
                data[off + k * elem:off + (k + 1) * elem] = v.to_bytes(elem, "little")
            else:
                struct.pack_into("<" + f, data, off + k * elem, v)

    def aggregate(self, data, at, ty, items):
        members = [m for m in self.layout[ty][1]]
        pos = 0
        for x in items:
            if x[0] == "field":
                static = self.member_static.get((ty, x[1]), x[1])
                pos = next((k for k, m in enumerate(members) if m[0] == static), None)
                if pos is None:
                    self.unknown.append((ty, x[1], "no such member"))
                    return
                x = x[2]
            m = members[pos]
            self.fill(data, (m[0], m[1], m[2], m[3], at + m[4], m[5]), x, ty)
            pos += 1

    def theme(self):
        p = os.path.join(self.src, "release/datafiles/userdef/userdef_default_theme.c")
        text, defines = cpp.preprocess(open(p, encoding="utf-8").read(), cpp.DEFINES)
        mac = {name: (params, cpp.tokenize(body)) for _, name, params, body in defines}
        toks = cpp.tokenize("\n".join("" if x.startswith("#") else x for x in text.split("\n")))
        k = next(k for k, t in enumerate(toks) if t.text == "U_theme_default")
        e = cpp.Parser(cpp.expand(toks[k + 2:], mac)).init()
        data = bytearray(self.default("bTheme"))
        self.aggregate(data, 0, "bTheme", e[1])
        self.done["bTheme"] = bytes(data)


def runs(data):
    """The bytes that aren't zero, as (offset, bytes), short gaps included."""
    out, i, n = [], 0, len(data)
    while i < n:
        if data[i] == 0:
            i += 1
            continue
        j = last = i
        while j < n and j - last < 8 and j - i < 60000:
            if data[j]:
                last = j
            j += 1
        out.append((i, data[i:last + 1]))
        i = last + 1
    return out


def main():
    src, cache = sys.argv[1:3]
    d = Defaults(src, cpp.Constants.load(src, cache))
    d.theme()
    blob = bytearray()
    for index, name in enumerate(d.order):
        r = runs(d.default(name)) if name in d.inits or name in d.done else []
        if r:
            blob += struct.pack("<HI", index, len(r))
            for off, b in r:
                blob += struct.pack("<IH", off, len(b)) + b
    out = os.path.join(HERE, "../../rna/src")
    with open(os.path.join(out, "dna_defaults.bin"), "wb") as f:
        f.write(blob)
    rows = sorted((d.struct_alias.get(s, s), new, old) for (s, new), old in d.member_static.items())
    with open(os.path.join(out, "dna_renames.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Written by crates/makesrna/tools/dna_defaults.py from
// source/blender/makesdna/intern/dna_rename_defs.h (v5.3.1). Do not edit; run it again.

//! Members of DNA structs whose name in the code isn't the one files store: struct (its name in
//! the code), member in the code, member in files.

#[rustfmt::skip]
pub(crate) static MEMBER_RENAMES: &[(&str, &str, &str)] = &[
""")
        for r in rows:
            f.write("    (%s),\n" % ", ".join(f'"{x}"' for x in r))
        f.write("];\n")
    print(f"{len(blob)} bytes of defaults, {len(rows)} renamed members, {len(d.unknown)} initialisers not understood")
    for u in d.unknown:
        print("  ", *u)
    missing = [n for n in d.order[1:] if n not in d.inits]
    print("structs whose header wasn't found:", missing)


if __name__ == "__main__":
    main()
