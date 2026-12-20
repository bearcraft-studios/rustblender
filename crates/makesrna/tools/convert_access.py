# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Converts the getters and setters that only read or write members of the data's DNA struct.

    py -3 convert_access.py BLENDER_SRC CACHE_FILE

Output: ../src/runtime/access.rs. A function is converted when every statement of it is one this
script knows and every member it names is in DNA; nothing is guessed, the others stay to be ported
by hand.
"""

import os
import re
import sys

import cpp
import dna_defaults

HERE = os.path.dirname(os.path.abspath(__file__))
CAST = r"(?:static_cast|id_cast|reinterpret_cast)<(?:const )?(\w+) \*>\(\s*ptr->(data|owner_id)\)$"
DECL = re.compile(r"^(?:const )?(\w+) \*\s*(\w+) = (?:" + CAST + r"|ptr->data_as<(\w+)>\(\)$)")
# The data a pointer member of the last declared one points at.
DECL2 = re.compile(r"^(?:const )?(\w+) \*\s*(\w+) = (?:(?:static_cast|reinterpret_cast|id_cast)<(?:const )?(\w+) \*>\(\s*)?(\w+)->([\w.]+)\)?$")
RUST_WORDS = {"type", "use", "ref", "mod", "loop", "move", "in", "match", "final", "box"}
INTS = {"char", "uchar", "int8_t", "short", "ushort", "int", "uint", "int64_t", "uint64_t"}


class Cant(Exception):
    pass


def unsigned_members():
    """The members declared `unsigned`, which the SDNA drops, as (struct, member)."""
    out, struct = {}, None
    for line in open(os.path.join(HERE, "../../dna/src/generated.rs"), encoding="utf-8"):
        if m := re.match(r"pub (?:struct|union) (\w+)", line):
            struct = m[1]
        elif m := re.match(r" +pub (?:r#)?(\w+): \[*(u16|u32)\b", line):
            out[struct, m[1]] = {"u16": "ushort", "u32": "uint"}[m[2]]
    return out


UNSIGNED = unsigned_members()


def functions(path):
    text, _ = cpp.preprocess(open(path, encoding="utf-8").read(), cpp.DEFINES | {"RNA_RUNTIME"})
    for m in re.finditer(r"^(?:static )?(bool|int|float|void|PointerRNA) (rna_\w+)\(([^)]*)\)\n\{\n(.*?)^\}", text,
                         re.M | re.S):
        yield m[2], m[1], [" ".join(p.split()) for p in m[3].split(",")], m[4]


class Body:
    """One function's expressions, with the types of its variables."""

    inline = {}  # name: (parameter, expression) of functions that only tell something of their data

    def __init__(self, dna, consts):
        self.dna, self.c, self.vars, self.value, self.used = dna, consts, {}, None, set()
        self.base = {}  # where each variable's data is
        self.value_name = None

    def layout(self, ty):
        ty = self.dna.struct_static.get(ty, ty)
        if ty not in self.dna.layout:
            raise Cant(f"{ty} is not in DNA")
        return ty, self.dna.layout[ty][1]

    def place(self, e):
        """(Rust place, SDNA type, is a pointer, array lengths) of a member expression."""
        if e[0] == "paren":
            return self.place(e[1])
        if e[0] == "name" and e[1] in self.vars:
            return e[1], self.vars[e[1]], True, []
        if e[0] == "index":
            p, ty, ptr, dims = self.place(e[1])
            if not dims:
                raise Cant("index of a pointer")
            n = self.c.eval(e[2], ["blender"])
            if not 0 <= n < dims[0]:
                raise Cant("index out of range")
            return f"{p}[{n}]", ty, ptr, dims[1:]
        if e[0] == "member":
            p, ty, ptr, dims = self.place(e[1])
            if dims or (ptr != (e[2] == "->")) or (ptr and e[1][0] != "name"):
                raise Cant("through a pointer")
            static, members = self.layout(ty)
            name = self.dna.member_static.get((static, e[3]), e[3])
            for mname, mty, mptr, full, _, _ in members:
                if mname == name:
                    ids = [int(x) for x in re.findall(r"\[(\d+)\]", full)]
                    field = "r#" + e[3] if e[3] in RUST_WORDS else e[3]
                    if mty in ("short", "int") and not mptr:
                        mty = UNSIGNED.get((ty, e[3]), mty)
                    return f"{p}.{field}", mty, mptr, ids
            raise Cant(f"{ty}.{e[3]} is not in DNA")
        raise Cant(f"place {e[0]}")

    def read(self, e, want):
        """A member as a Rust value."""
        p, ty, ptr, dims = self.place(e)
        if want == "bool" and p in self.vars:
            return "true"  # The data itself: its struct has been read.
        if dims:
            raise Cant("a whole array")
        if ptr:
            if want == "bool":
                return f"!{p}.is_null()"
            raise Cant("a pointer's value")
        if ty not in INTS | {"float", "double"}:
            raise Cant(f"value of type {ty}")
        if want == "bool":
            return f"{p} != {'0.0' if ty in ('float', 'double') else '0'}"
        if want == "f32":
            return p if ty == "float" else f"f32::from({p})" if ty == "short" else f"{p} as f32"
        if ty in ("float", "double"):
            raise Cant("a float as a whole number")
        # `char` is unsigned in the original, and `u8` in the Rust structs.
        return p if ty == "int" else f"{p}.cast_signed()" if ty == "uint" else \
            f"i32::from({p})" if ty in ("short", "ushort", "char", "uchar", "int8_t") else f"{p} as i32"

    def through(self, m):
        """Declares the data behind a pointer (DECL2)."""
        if m[4] not in self.vars or (m[3] and m[3] != m[1]):
            raise Cant("declaration")
        tree = cpp.Parser(cpp.tokenize(f"{m[4]}->{m[5]}")).expr()
        place, ty, ptr, dims = self.place(tree)
        if not ptr or dims or (not m[3] and ty != m[1]):
            raise Cant("declaration")
        self.layout(m[1])
        _, path = self.offset(tree)
        self.base[m[2]] = f"super::target(r, {self.base[m[4]]}.offset(offset_of!(dna::{self.vars[m[4]]}, {path})))?"
        self.vars[m[2]] = m[1]

    def counted(self, e, what, want):
        """The length of a list in the data's own struct."""
        p, ty, ptr, dims = self.place(e)
        var, path = self.offset(e)
        if ty != "ListBase" or ptr or dims:
            raise Cant("count")
        at = f"{self.base[var]}.offset(offset_of!(dna::{self.vars[var]}, {path}))"
        if what == "is_empty":
            return f"super::count(r, {at})? == 0"
        return f"super::count(r, {at})?"

    def const(self, name):
        e = self.c.find(name, ["blender"])
        v = self.c.value(name, ["blender"])
        if v is None or isinstance(v, str):
            raise Cant(name)
        path = re.sub(r"^blender::", "", e[0]) if e else name
        self.used.add(path)
        return "consts::" + path, v

    def expr(self, e, want):
        k = e[0]
        if k == "paren":
            return self.expr(e[1], want)
        if k == "name" and e[1] == self.value_name:
            return self.value_as(want)
        if k in ("member", "index") or (k == "name" and e[1] in self.vars):
            return self.read(e, want)
        if k == "name" and e[1] in ("true", "false"):
            return e[1] if want == "bool" else str(int(e[1] == "true")) + (".0" if want == "f32" else "")
        if k in ("name", "num"):
            if k == "name":
                path, v = self.const(e[1])
                text = path
            else:
                v = self.c.eval(e)
                text = str(v)
            if want == "bool":
                return "true" if v else "false"
            if want == "f32":
                return f"{float(v)!r}" if k == "num" else f"{text} as f32"
            if isinstance(v, float):
                raise Cant("float constant")
            return str(int(v)) if k == "num" else text
        if k == "call" and e[1] == ("name", "ELEM"):
            x = self.expr(e[2][0], "i32")
            t = f"[{', '.join(self.expr(a, 'i32') for a in e[2][1:])}].contains(&({x}))"
            return t if want == "bool" else f"i32::from({t})"
        if k == "call" and e[1][0] == "member" and not e[2] and e[1][3] in ("count", "is_empty"):
            return self.counted(e[1][1], e[1][3], want)
        if k == "call" and e[1][0] == "name" and e[1][1].split("::")[-1] in self.inline and len(e[2]) == 1:
            param, body = self.inline[e[1][1].split("::")[-1]]
            a = e[2][0]
            if a[:2] != ("un", "*") or a[2][0] != "name":
                raise Cant("inline")
            return f"({self.expr(cpp.Parser(cpp.tokenize(body.replace(param + '.', a[2][1] + '->').replace(f'({param})', f'(*{a[2][1]})'))).expr(), want)})"
        if k in ("cast", "construct") or (k == "call" and e[1][0] == "name" and len(e[2]) == 1):
            ty = e[1] if k != "call" else e[1][1]
            x = e[2] if k == "cast" else e[2][0]
            if ty in ("int", "bool", "float") or re.match(r"(\w+::)*e[A-Z]\w*$", ty):
                inner = {"bool": "bool", "float": "f32"}.get(ty, "i32")
                t = self.expr(x, inner)
                return t if inner == want else f"i32::from({t})" if (inner, want) == ("bool", "i32") else \
                    f"({t}) != 0" if (inner, want) == ("i32", "bool") else self.bad("cast")
            raise Cant(f"call {ty}")
        if k == "call" and e[1][0] == "name" and want in ("i32", "f32") and \
                e[1][1] in ("std::min", "std::max", "min_ii", "max_ii", "min_ff", "max_ff", "std::clamp", "clamp_i", "clamp_f"):
            a = [self.wrap(self.expr(x, want)) for x in e[2]]
            f = e[1][1].replace("std::", "").split("_")[0]
            if f != "clamp" and re.match(r"-?[\d.]+$", a[0]):
                a.reverse()  # a number by itself has no type to call this on
            return f"{a[0]}.clamp({a[1]}, {a[2]})" if f == "clamp" else f"{a[0]}.{f}({a[1]})"
        if k == "un" and e[1] == "!":
            t = self.wrap(self.expr(e[2], "bool"))
            return f"!{t}" if want == "bool" else f"i32::from(!{t})"
        if k == "un" and e[1] == "-" and want != "bool":
            return f"-{self.wrap(self.expr(e[2], want))}"
        if k == "un" and e[1] == "~" and want == "i32":
            return f"!{self.wrap(self.expr(e[2], want))}"
        if k == "cond":
            c = self.expr(e[1], "bool")
            return f"if {c} {{ {self.expr(e[2], want)} }} else {{ {self.expr(e[3], want)} }}"
        if k == "bin":
            op, a, b = e[1:]
            if op in ("&&", "||"):
                a, b = self.expr(a, "bool"), self.expr(b, "bool")
                plain = "true" if op == "&&" else "false"
                t = b if a == plain else a if b == plain else f"{self.wrap(a)} {op} {self.wrap(b)}"
            elif op in ("==", "!=") and b in (("name", "true"), ("name", "false")):
                yes = (b[1] == "true") == (op == "==")
                t = self.expr(a, "bool") if yes else f"!{self.wrap(self.expr(a, 'bool'))}"
            elif op in ("==", "!=", "<", ">", "<=", ">="):
                kind = "f32" if self.is_float(a) or self.is_float(b) else "i32"
                if ("name", "nullptr") in (a, b):
                    p = self.place(a if b == ("name", "nullptr") else b)
                    if not p[2]:
                        raise Cant("comparison with null")
                    if p[0] in self.vars:
                        return "false" if op == "==" else "true"
                    t = ("" if op == "==" else "!") + f"{p[0]}.is_null()"
                else:
                    t = f"{self.wrap(self.expr(a, kind))} {op} {self.wrap(self.expr(b, kind))}"
            else:
                if want == "bool":
                    return f"({self.expr(e, 'i32')}) != 0"
                if op == "/" and want == "i32":
                    raise Cant("whole division")
                if op in "&|^%" and want == "f32" or op in ("<<", ">>"):
                    raise Cant("bits")
                return f"{self.wrap(self.expr(a, want))} {op} {self.wrap(self.expr(b, want))}"
            return t if want == "bool" else f"i32::from({t})" if want == "i32" else self.bad("truth as a float")
        raise Cant(f"expression {k}")

    @staticmethod
    def bad(what):
        raise Cant(what)

    @staticmethod
    def offset(e):
        """(variable, member path) of a member that is in the variable's own struct."""
        path = []
        while e[0] == "paren":
            e = e[1]
        while e[0] == "member":
            path.insert(0, "r#" + e[3] if e[3] in RUST_WORDS else e[3])
            if e[2] == "->" and e[1][0] != "name":
                raise Cant("through a pointer")
            e = e[1]
        if e[0] != "name" or not path:
            raise Cant("address")
        return e[1], ".".join(path)

    @staticmethod
    def wrap(t):
        return t if re.match(r"!?[\w.:\[\]]+$|[\w:.]+\([^()]*\)$", t) else f"({t})"

    def is_float(self, e):
        if e[0] == "paren":
            return self.is_float(e[1])
        if e[0] == "num":
            return isinstance(self.c.eval(e), float)
        if e[0] in ("member", "index"):
            return self.place(e)[1] in ("float", "double")
        if e[0] == "bin":
            return self.is_float(e[2]) or self.is_float(e[3])
        return e[0] == "name" and e[1] == self.value_name and self.value == "f32"

    def value_as(self, want):
        if want == self.value:
            return "v"
        conv = {("bool", "i32"): "i32::from(v)", ("i32", "bool"): "v != 0", ("i32", "f32"): "v as f32"}
        return conv.get((self.value, want)) or self.bad("value's type")

    def store(self, target, text_of):
        """An assignment to a member."""
        p, ty, ptr, dims = self.place(target)
        if ptr or dims:
            raise Cant("stores a pointer or an array")
        if ty == "float":
            return f"{p} = {text_of('f32')};"
        if ty not in INTS:
            raise Cant(f"stores {ty}")
        t = text_of("i32")
        rust = {"char": "u8", "uchar": "u8", "int8_t": "i8", "short": "i16", "ushort": "u16", "int": None,
                "uint": "u32", "int64_t": "i64", "uint64_t": "u64"}[ty]
        return f"{p} = {t};" if rust is None else f"{p} = {self.wrap(t)} as {rust};"

    def statement(self, s):
        """One statement of a setter."""
        p = cpp.Parser(cpp.tokenize(s))
        e = p.expr()
        if p.i != len(p.t):
            raise Cant("statement")
        if e[0] == "assign" and e[1] == "=" and e[2] == ("name", self.value_name) and self.value in ("i32", "f32"):
            return f"v = {self.expr(e[3], self.value)};"
        if e[0] == "call" and e[1][0] == "name" and e[2] and e[2][0] == ("name", self.value_name) and self.value in ("i32", "f32"):
            b = [self.expr(x, self.value) for x in e[2][1:]]
            a = [self.wrap(x) for x in b]
            if e[1][1] == "CLAMP" and len(a) == 2:
                # As the original's macro does: no panic when the limits cross.
                return f"v = if v < {a[0]} {{ {b[0]} }} else if v > {a[1]} {{ {b[1]} }} else {{ v }};"
            if e[1][1] in ("CLAMP_MIN", "CLAMP_MAX") and len(a) == 1:
                return f"v = v.{'max' if e[1][1].endswith('MIN') else 'min'}({a[0]});"
        if e[0] == "assign":
            if e[1] == "=":
                return self.store(e[2], lambda w: self.expr(e[3], w))
            if e[1] in ("|=", "&="):
                return self.store(e[2], lambda w: f"{self.wrap(self.read(e[2], w))} {e[1][0]} {self.wrap(self.expr(e[3], w))}")
        if e[0] == "call" and e[1] == ("name", "SET_FLAG_FROM_TEST") and len(e[2]) == 3:
            flag = self.wrap(self.expr(e[2][2], "i32"))
            on, off = (self.store(e[2][0], lambda w, f=f: f"{self.wrap(self.read(e[2][0], w))} {f}")
                       for f in (f"| {flag}", f"& !{flag}"))
            return f"if {self.expr(e[2][1], 'bool')} {{ {on} }} else {{ {off} }}"
        m = e[0] == "call" and e[1][0] == "name" and re.match(r"(?:copy|negate)_v(\d)_v(\d)$", e[1][1])
        if m and m[1] == m[2] and e[2][1] == ("name", self.value_name):
            pl, ty, ptr, dims = self.place(e[2][0])
            if ty == "float" and not ptr and dims and dims[0] >= int(m[1]) and len(dims) == 1:
                return f"for (to, from) in {pl}.iter_mut().zip(v).take({m[1]}) {{ *to = {'-' if e[1][1][0] == 'n' else ''}*from; }}"
        raise Cant("statement " + s[:40])


def statements(toks):
    """A body as a tree: text of simple statements, and ("if", condition, then, else)."""
    out, i = [], 0

    def block(i):
        if toks[i].text == "{":
            depth, j = 1, i + 1
            while depth:
                depth += (toks[j].text == "{") - (toks[j].text == "}")
                j += 1
            return statements(toks[i + 1:j - 1]), j
        j = next(j for j in range(i, len(toks)) if toks[j].text == ";")
        return statements(toks[i:j + 1]), j + 1
    while i < len(toks):
        if toks[i].text == "if":
            args, j = cpp.call_args(toks, i + 2)
            if len(args) != 1:
                raise Cant("condition")
            then, j = block(j + 1)
            other = None
            if j < len(toks) and toks[j].text == "else":
                if toks[j + 1].text == "if":
                    # Everything that still belongs to this chain.
                    start = j + 1
                    while j < len(toks) and toks[j].text == "else" and toks[j + 1].text == "if":
                        _, j = cpp.call_args(toks, j + 3)
                        _, j = block(j + 1)
                    if j < len(toks) and toks[j].text == "else":
                        _, j = block(j + 1)
                    other = statements(toks[start:j])
                else:
                    other, j = block(j + 1)
            out.append(("if", args[0], then, other))
            i = j
            continue
        if toks[i].text == "switch":
            args, j = cpp.call_args(toks, i + 2)
            j += 2  # past the bracket and the brace
            cases = []
            while toks[j].text != "}":
                labels = []
                while toks[j].text in ("case", "default"):
                    k = next(k for k in range(j, len(toks)) if toks[k].text == ":")
                    labels.append(toks[j + 1:k] if toks[j].text == "case" else None)
                    j = k + 1
                if not labels:
                    raise Cant("switch")
                start = j
                depth = 0
                while depth or toks[j].text not in ("case", "default", "}"):
                    depth += (toks[j].text == "{") - (toks[j].text == "}")
                    j += 1
                inner = toks[start:j]
                if inner and inner[0].text == "{" and inner[-1].text == "}":
                    inner = inner[1:-1]
                cases.append((labels, [s for s in statements(inner) if s != "break"]))
            out.append(("switch", args[0], cases))
            i = j + 1
            continue
        if toks[i].text in ("for", "while", "do", "{"):
            raise Cant(toks[i].text)
        j = next(j for j in range(i, len(toks)) if toks[j].text == ";")
        out.append("".join((" " if t.sp and k else "") + t.text for k, t in enumerate(toks[i:j])))
        i = j + 1
    return out


def pointer(body, st, lets, owner):
    """A getter of a pointer to data in DNA."""
    # The last step may have a name of its own.
    if len(st) == 2 and all(isinstance(s, str) for s in st) and \
            (m := re.match(r"(?:const )?\w+ \*(\w+) = (.*)$", st[0])) and re.search(r"[ (]" + m[1] + r"\)+$", st[1]):
        st = [re.sub(r"([ (])" + m[1] + r"(\)+)$", lambda x: x[1] + m[2] + x[2], st[1])]
    m = len(st) == 1 and isinstance(st[0], str) and re.match(
        r"return (RNA_pointer_create_with_parent|RNA_id_pointer_create)\(\s*(.*)\)$", st[0])
    if not m:
        raise Cant("pointer")
    if m[1] == "RNA_id_pointer_create":
        e = re.sub(r"^(?:reinterpret_cast|id_cast|static_cast)<(?:const )?ID \*>\((.*)\)$", r"\1", m[2])
        name = None
    else:
        a = re.match(r"\*ptr, ?RNA_(\w+), ?(.*)$", m[2])
        if not a:
            raise Cant("pointer")
        name, e = a[1], a[2]
    if name and e in ("ptr->data", "ptr->owner_id", "nullptr"):
        to = {"ptr->data": "p.data.clone()", "nullptr": "rna::Data::Null",
              "ptr->owner_id": "p.owner_id.map_or(rna::Data::Null, rna::Data::Dna)"}[e]
        return f'|r, p| r.pointer_create_with_parent(p, super::of_name(r, "{name}")?, {to})'
    index = re.match(r"(?:static_cast<\w+ \*>\(\s*)?BLI_findlink\(&(\w+->[\w.]+), (\w+->[\w.]+(?: - 1)?)\)\)?$", e)
    e = "&" + index[1] if index else e
    tree = cpp.Parser(cpp.tokenize(e.lstrip("&"))).expr()
    var, path = body.offset(tree)
    place, ty, ptr, dims = body.place(tree)
    if var not in body.vars or dims or ptr == e.startswith("&"):
        raise Cant("pointer's target")
    own = dict(zip((n for n, _ in lets), owner))[var]
    at = f"{'p.owner_id.ok_or(rna::RnaError::NoData)?' if own else 'p.dna()?'}.offset(offset_of!(dna::{body.vars[var]}, {path}))"
    if index:
        if name is None or ty != "ListBase":
            raise Cant("pointer's target")
        head = "".join(f"let {n}: &dna::{t} = {'r.id' if o else 'r.dna'}(p)?; " for (n, t), o in zip(lets, owner)
                       if index[2].startswith(n + "->"))
        number = body.expr(cpp.Parser(cpp.tokenize(index[2])).expr(), "i32")
        return f'|r, p| {{ {head}super::nth(r, p, {at}, {number}, "{name}") }}'
    if name is None:
        if not ptr:
            raise Cant("pointer's target")
        return f"|r, p| super::pointed_id(r, {at})"
    return f'|r, p| super::{"pointed" if ptr else "part"}(r, p, {at}, "{name}")'


def with_text(st, value):
    """A copy of a text that may be missing, as the plain copy: both give an empty text then."""
    if isinstance(st, str):
        m = re.match(r"strcpy\(" + value + r', \(?(\w+->[\w.]+) == nullptr\)? \? "" : \1\)$', st) or \
            re.match(r"strcpy\(" + value + r', \(?(\w+->[\w.]+)(?: != nullptr)?\)? \? \1 : ""\)$', st)
        return f"strcpy({value}, {m[1]})" if m else st
    cond = "".join((" " if t.sp and k else "") + t.text for k, t in enumerate(st[1]))
    m = re.match(r"(\w+->[\w.]+)(?: != nullptr)?$", cond)
    if m and st[2] == [f"strcpy({value}, {m[1]})"] and st[3] and len(st[3]) == 1 and \
            re.match(value + r"\[0\] = '\\0'$", str(st[3][0])):
        return st[2][0]
    raise Cant("shape")


def vertex_group(body, st, lets):
    """The settings that name a vertex group of the owner object."""
    m = len(st) == 1 and isinstance(st[0], str) and re.match(
        r"rna_object_vgroup_name_(index_get|index_set|set)\(ptr, value, &?(\w+)->([\w.]+)(?:, sizeof\(\2->\3\))?\)$", st[0])
    if not m or len(lets) != 1 or m[2] != lets[0][0]:
        return None
    name, ty = lets[0]
    place, t, ptr, dims = body.place(cpp.Parser(cpp.tokenize(f"{m[2]}->{m[3]}")).expr())
    if ptr or (m[1] == "set") != (t == "char" and len(dims) == 1) or (m[1] != "set" and t != "short"):
        raise Cant("vertex group")
    own = f"let {name}: &mut dna::{ty} = r.dna_mut(p)?;"
    if m[1] == "index_get":
        return "StringGet", (f"|r, p| {{ let {name}: &dna::{ty} = r.dna(p)?; "
                             f"super::vertex_groups::name_of(r, p, i32::from({place})) }}")
    if m[1] == "index_set":
        return "StringSet", (f"|r, p, v| {{ let group = super::vertex_groups::index_of(r, p, v)?; {own} "
                             f"{place} = group as i16; Ok(()) }}")
    return "StringSet", (f"|r, p, v| {{ let name = super::vertex_groups::checked(r, p, v)?; {own} "
                         f"super::strncpy(&mut {place}, name); Ok(()) }}")


def returned(body, st, want):
    """What a getter's statements return, as a Rust expression of `Res`."""
    if not st:
        raise Cant("returns nothing")
    first, rest = st[0], st[1:]
    if isinstance(first, str):
        if not first.startswith("return ") or rest:
            raise Cant("shape")
        return f"Ok({body.expr(cpp.Parser(cpp.tokenize(first[7:])).expr(), want)})"
    if first[0] != "if":
        raise Cant("switch")
    cond = body.expr(cpp.Parser(first[1]).expr(), "bool")
    other = returned(body, rest if first[3] is None else first[3], want)
    if first[3] is not None and rest:
        raise Cant("shape")
    return f"if {cond} {{ {returned(body, first[2], want)} }} else {{ {other} }}"


def changes(body, st):
    """A setter's statements."""
    out = ""
    for s in st:
        if isinstance(s, str):
            if s.startswith("return"):
                raise Cant("early return")
            out += body.statement(s) + " "
        elif s[0] != "if":
            raise Cant("switch")
        else:
            out += f"if {body.expr(cpp.Parser(s[1]).expr(), 'bool')} {{ {changes(body, s[2])}}} "
            if s[3] is not None:
                out += f"else {{ {changes(body, s[3])}}} "
    return out


def convert(body, ret, params, text, is_enum):
    """(kind of callback, Rust closure)."""
    st = statements(cpp.tokenize(text))
    if params[0] not in ("PointerRNA *ptr", "const PointerRNA *ptr"):
        raise Cant("signature")
    st = [s for s in st if not (isinstance(s, str) and s.startswith("BLI_assert("))]
    lets, owner = [], []
    while st and isinstance(st[0], str) and (m := DECL.match(st[0])):
        if m[1] != (m[3] or m[5]):
            raise Cant("declaration")
        body.vars[m[2]] = m[1]
        body.base[m[2]] = "p.owner_id.ok_or(rna::RnaError::NoData)?" if m[4] == "owner_id" else "p.dna()?"
        lets.append((m[2], m[1]))
        owner.append(m[4] == "owner_id")
        st.pop(0)
    behind = []
    while lets and st and isinstance(st[0], str) and (m := DECL2.match(st[0])):
        body.through(m)
        behind.append(m[2])
        st.pop(0)
    if len(params) == 1 and ret == "PointerRNA" and st:
        if behind:
            raise Cant("pointer behind a pointer")
        return "PointerGet", pointer(body, st, lets, owner)
    if not lets or not st:
        raise Cant("shape")
    if ret == "void" and len(params) == 2 and (group := vertex_group(body, st, lets)):
        return group
    head = head_mut = ""
    for (name, ty), own in zip(lets, owner):
        body.layout(ty)
        get = "r.id" if own else "r.dna"
        head += f"let {name}: &dna::{ty} = {get}(p)?; "
        head_mut += f"let {name}: &mut dna::{ty} = {get}_mut(p)?; "
    for name in behind:
        head += f"let {name}: &dna::{body.vars[name]} = r.main()?.dna({body.base[name]})?; "
    if behind:
        # Only the data behind is changed, and what led there isn't asked again.
        head_mut = (f"let at = {body.base[behind[-1]]}; let {behind[-1]}: &mut dna::{body.vars[behind[-1]]} = "
                    "r.main_mut()?.dna_mut(at)?; ")
        after = re.split(r"\b" + behind[-1] + r" =", text, maxsplit=1)[1].partition(";")[2]
        setter = ret == "void" and len(params) == 2 and not re.match(r"(char|float|int|bool) (\*|\w+\[)", params[1])
        if setter and (len(behind) > 1 or any(re.search(rf"\b{n}\b", after) for n, _ in lets)):
            raise Cant("two structs to change")
        if setter:
            lets = lets[:1]
    head, head_mut = head.strip(), head_mut.strip()
    body.value_name = None
    if len(params) == 1 and ret in ("bool", "int", "float"):
        want = {"bool": "bool", "int": "i32", "float": "f32"}[ret]
        kind = {"bool": "BoolGet", "int": "EnumGet" if is_enum else "IntGet", "float": "FloatGet"}[ret]
        return kind, f"|r, p| {{ {head} {returned(body, st, want)} }}"
    if ret != "void" or len(params) != 2:
        raise Cant("signature")
    if not all(isinstance(s, str) for s in st) and "*" in params[1] and not params[1].startswith("char"):
        raise Cant("shape")
    m = re.match(r"(const )?(bool|int|float|char) (\*?)(\w+)(\[\d*\])?$", params[1])
    if not m:
        raise Cant("signature")
    array = bool(m[3] or m[5])
    body.value_name = m[4]
    if m[2] == "char":
        st = [with_text(st[0], m[4])] if len(st) == 1 else st
        c = re.match(r"strcpy\(" + m[4] + r", (.+)\)$", st[0]) if not m[1] and len(st) == 1 else None
        if c:
            pl, t, ptr, dims = body.place(cpp.Parser(cpp.tokenize(c[1])).expr())
            if t == "char" and ptr and not dims:
                var, path = body.offset(cpp.Parser(cpp.tokenize(c[1])).expr())
                if var == lets[-1][0] and not owner[-1]:
                    return "StringGet", f"|r, p| super::pointed_text(r, p.dna()?.offset(offset_of!(dna::{lets[-1][1]}, {path})))"
            if t == "char" and not ptr and len(dims) == 1:
                return "StringGet", f"|r, p| {{ {head} Ok(super::chars(&{pl})) }}"
        raise Cant("string")
    if array and not m[1]:
        c = re.match(r"copy_v(\d)_v(\d)\(" + m[4] + r", (.+)\)$", st[0]) if len(st) == 1 else None
        if c and c[1] == c[2] and m[2] == "float":
            pl, t, ptr, dims = body.place(cpp.Parser(cpp.tokenize(c[3])).expr())
            if t == "float" and not ptr and len(dims) == 1:
                return "FloatArrayGet", (f"|r, p, v| {{ {head} for (to, from) in v.iter_mut().zip({pl}).take({c[1]}) "
                                         "{ *to = from; } Ok(()) }")
        raise Cant("array")
    if array and m[2] != "float":
        raise Cant("array")
    body.value = {"bool": "bool", "int": "i32", "float": "f32"}[m[2]]
    kind = {"bool": "BoolSet", "int": "EnumSet" if is_enum else "IntSet", "float": "FloatSet"}[m[2]]
    if array:
        kind, body.value = "FloatArraySet", "array"
    if len(lets) != 1:
        raise Cant("two structs to change")
    changed = changes(body, st)
    own = "let mut v = v; " if re.search(r"(?<!let )\bv = ", changed) else ""
    return kind, f"|r, p, v| {{ {own}{head_mut} {changed}Ok(()) }}"


def inline(path):
    """The functions of a file that return one expression of a reference."""
    text, _ = cpp.preprocess(open(path, encoding="utf-8").read(), cpp.DEFINES)
    for m in re.finditer(r"^(?:static )?bool (\w+)\(const \w+ &(\w+)\)\n\{\n\s*(?:BLI_assert[^;]*;\s*)?return ([^;]*);\s*\}", text, re.M):
        Body.inline[m[1]] = (m[2], " ".join(m[3].split()))


def main():
    src, cache = sys.argv[1:3]
    inline(os.path.join(src, "source/blender/blenkernel/intern/brush.cc"))
    consts = cpp.Constants.load(src, cache)
    dna = dna_defaults.Defaults(src, consts)
    uses = ""
    for n in os.listdir(os.path.join(HERE, "../src/define")):
        uses += open(os.path.join(HERE, "../src/define", n), encoding="utf-8").read()
    wanted = set(re.findall(r'Some\("(rna_\w+)"\)', uses))
    enums = set(re.findall(r'"(rna_\w+)"', " ".join(re.findall(r"def_property_enum_funcs\(([^;]*)\);", uses))))
    for n in os.listdir(os.path.join(HERE, "../src/runtime")):
        if n != "access.rs":
            wanted -= set(re.findall(r'"(rna_\w+)"', open(os.path.join(HERE, "../src/runtime", n), encoding="utf-8").read()))
    d, rows, files, why, tried = os.path.join(src, "source/blender/makesrna/intern"), [], set(), {}, 0
    for n in sorted(os.listdir(d)):
        if not (n.startswith("rna_") and n.endswith(".cc")):
            continue
        for name, ret, params, text in functions(os.path.join(d, n)):
            if name not in wanted or not re.search(r"_(get|set)$", name):
                continue
            tried += 1
            body = Body(dna, consts)
            try:
                kind, rust = convert(body, ret, params, text, name in enums)
            except (Cant, cpp.Unknown, SyntaxError, IndexError, TypeError, KeyError) as e:
                why[str(e).split(" ")[0]] = why.get(str(e).split(" ")[0], 0) + 1
                continue
            rows.append(f'    ("{name}", Func::{kind}({rust})),\n')
            files.add(n)
    with open(os.path.join(HERE, "../src/runtime/access.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by tools/convert_access.py;
// run it again rather than change this:
%s
//! Getters and setters that only read or write members of the data's own struct.

use crate::consts;
use rna::{Func, Registry};
use std::mem::offset_of;

static FUNCS: &[(&str, Func)] = &[
%s];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
""" % ("".join(f"// {x}\n" for x in sorted(files)), "".join(sorted(rows))))
    print(f"{len(rows)} of {tried} getters and setters converted;", sorted(why.items(), key=lambda x: -x[1])[:14])


if __name__ == "__main__":
    main()
