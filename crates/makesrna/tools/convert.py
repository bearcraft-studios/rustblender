# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Converts the definition halves of the original's rna_*.cc to Rust.

    py -3 convert.py BLENDER_SRC CACHE_FILE [FILE...]

Output: ../src/define/rna_*.rs and ../src/consts.rs (run convert_refine.py first: the constants
it uses are written here too). Every definition of a file is converted, or
replaced by the one of the same name in by_hand/rna_*.rs, where definitions that need a person's
hand are kept; what can't be converted and has none there is listed at the end (and nothing is
guessed). The halves compiled only into the program (RNA_RUNTIME: getters, setters, updates) are
ported by hand in ../src/runtime.
"""

import os
import re
import sys

import convert_node_rna
import cpp
from cpp import Tok, Unknown

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "../src")
NOT_DEFINITIONS = {"rna_access.cc", "rna_define.cc", "rna_path.cc", "rna_access_compare_override.cc",
                   "rna_path_test.cc"}

# How the methods of BlenderRna take the original's `const char *`: O where null is allowed.
NULLABLE = {
    "RNA_def_struct": {2}, "RNA_def_struct_sdna_from": {2}, "RNA_def_struct_refine_func": {1},
    "RNA_def_struct_idprops_func": {1}, "RNA_def_struct_system_idprops_func": {1},
    "RNA_def_struct_register_funcs": {1, 2, 3}, "RNA_def_struct_path_func": {1},
    "RNA_def_struct_translation_context": {1}, "RNA_def_property_translation_context": {1},
    "RNA_def_string": {2}, "RNA_def_string_file_path": {2}, "RNA_def_string_dir_path": {2},
    "RNA_def_string_file_name": {2}, "RNA_define_fallback_property_update": {1}, "RNA_def_function": {2},
}
# Structs of the definitions' own tables: their fields, in the original's order.
STRUCTS = {
    "IDFilterEnumPropertyItem": [("flag", "int64_t"), ("identifier", "const char *"), ("icon", "int"),
                                 ("name", "const char *"), ("description", "const char *")],
    "bNodeSocketStaticTypeInfo": [("socket_identifier", "const char *"), ("interface_identifier", "const char *"),
                                  ("type", "int"), ("subtype", "PropertySubType")],
    "EffectInfo": [("struct_name", "const char *"), ("ui_name", "const char *"), ("ui_desc", "const char *"),
                   ("func", "fn"), ("inputs", "int")],
    "MainCollectionDef": [("identifier", "const char *"), ("type", "const char *"), ("iter_begin", "const char *"),
                          ("name", "const char *"), ("description", "const char *"), ("func", "fn")],
}
# Statements changed before converting, where the original's C++ has no like in Rust: what they do
# is in by_hand, under the name the new text calls.
PATCHES = {
    "rna_sculpt_paint.cc": [(r"const EnumPropertyItem \*entry = rna_enum_shared_automasking_flag_items;\s*do \{.*?"
                             r"\} while \(\(\+\+entry\)->identifier\);", "rna_def_mesh_automasking_flags(srna);")],
    "rna_nodetree.cc": [(r"const auto define = \[&\].*?\n  \};", "")],
    "rna_space.cc": [(r"constexpr std::array<StringRefNull, BCONTEXT_TOT> filter_items = \{(.*?)\};\s*"
                      r"for \(const int i : IndexRange\(BCONTEXT_TOT\)\) \{.*?\n  \}", "rna_def_visible_tabs(srna);"),
                     (r"const IDFilterEnumPropertyItem \*individual_ids_and_categories.*?\n  \}\n",
                      "rna_def_id_filters(srna);\n"),
                     (r"static char experimental_prop_names.*?\n  \}\n", "rna_def_asset_id_filters(srna);\n")],
    "rna_scene.cc": [(r"static const EnumPropertyItem \*rna_enum_snap_element_individual_items =.*?;", "")],
}
# Only used by what is ported by hand.
IGNORED = {"max_memory_in_megabytes"}
HAND_TABLES = {"rna_enum_snap_element_individual_items": "items"}
HAND_FUNCS = {"rna_def_mesh_automasking_flags", "rna_def_visible_tabs", "rna_def_id_filters",
              "rna_def_asset_id_filters"}
ALL_NULLABLE = re.compile(r"RNA_def_property_(\w+_sdna|\w*_funcs?|update|\w+_default_func)$")
# Object-like macros of headers that stand for more than a number.
TEXT_MACROS = re.compile(r"^(BLI_STR_|RNA_ENUM_ITEM_|BLT_I18NCONTEXT|TIP_)")
KEYWORDS = {"type", "struct", "fn", "loop", "match", "move", "ref", "self", "use", "where", "in", "impl", "mod", "box",
            "final", "override", "virtual", "yield", "abstract", "async", "await", "dyn", "pub", "let", "mut"}
FLAG_TYPES = {"PropertyFlag": "u32", "ParameterFlag": "i16", "PropertyOverrideFlag": "i32", "StructFlag": "i32",
              "FunctionFlag": "i32", "PropertySubType": "i32", "eStringPropertySearchFlag": "i32"}
SYMBOLIC = {"PropertyType", "PropertyScaleType", "PropertyPathTemplateType"}


class Cant(Exception):
    """Something the converter doesn't know; the definition needs a person."""


def rust_str(s):
    out = []
    for c in s:
        if c in '"\\':
            out.append("\\" + c)
        elif c == "\n":
            out.append("\\n")
        elif c == "\t":
            out.append("\\t")
        elif ord(c) < 32 or c in "\u200b\u202a\u202c\ufeff\u00a0":
            out.append("\\u{%x}" % ord(c))
        else:
            out.append(c)
    return '"' + "".join(out) + '"'


def ident(s):
    return s + "_" if s in KEYWORDS else s


def float_text(v, f32):
    if f32:
        # The shortest decimal that gives the same float.
        for p in range(1, 18):
            t = "%.*g" % (p, v)
            if cpp.f32(float(t)) == v:
                break
    else:
        t = repr(float(v))
    v = float(t)
    if abs(v) >= 1e16 or (v and abs(v) < 1e-5):
        t = re.sub(r"e([+-])0*(\d+)", lambda m: "e" + m[1].replace("+", "") + m[2], "%.17g" % v if "e" not in t else t)
        return t if "e" in t or "." in t else t + ".0"
    t = repr(v)
    return t


class Func:
    def __init__(self, name, params, body, static, ret, file):
        self.name, self.params, self.body, self.static, self.ret, self.file = name, params, body, static, ret, file
        self.nullable = set()


class Converter:
    def __init__(self, src, constants):
        self.src, self.c = src, constants
        self.dir = os.path.join(src, "source/blender/makesrna/intern")
        self.used = {}  # constant path -> value
        self.api = self.read_api()
        self.funcs = {}  # (file, name) or name -> Func
        self.tables = {}  # name -> kind of global arrays
        self.problems = []
        self.aliases = {}
        self.pre = []
        self.files = {}

    def read_api(self):
        t = cpp.strip_comments(open(os.path.join(self.dir, "../RNA_define.hh"), encoding="utf-8").read())
        out = {}
        for m in re.finditer(r"\b(RNA_def\w*)\(([^;{]*?)\);", t):
            params = [re.sub(r"\s+", " ", a.strip()) for a in m[2].split(",")] if m[2].strip() else []
            out[m[1]] = [re.sub(r"\s*=.*", "", a) for a in params]
        return out

    # Reading

    def read(self, name):
        path = os.path.join(self.dir, name)
        defs = set(cpp.DEFINES)
        # Enums and constants of the file itself.
        self.c.read(path, defs)
        text = cpp.strip_comments(open(path, encoding="utf-8").read())
        for old, new in PATCHES.get(name, ()):
            text, n = re.subn(old, new, text, count=1, flags=re.S)
            assert n == 1, (name, old)
        text, _ = cpp.preprocess(text, defs)
        local, toks, chunk, start = {}, [], [], 1

        def flush(line):
            nonlocal chunk, start
            if chunk:
                toks.extend(self.expand(cpp.tokenize("\n".join(chunk), start), local))
            chunk, start = [], line + 1
        lines = text.split("\n")
        depth = 0
        for n, line in enumerate(lines, 1):
            if line.startswith("#"):
                m = re.match(r"#define (\w+)(\(([^)]*)\))?\s*(.*)", line)
                u = re.match(r"#undef (\w+)", line)
                if m or u:
                    flush(n)
                if m:
                    params = [p.strip() for p in m[3].split(",")] if m[2] else None
                    local[m[1]] = (params, cpp.tokenize(m[4]))
                elif u:
                    local.pop(u[1], None)
                elif '"UI_icons.hh"' in line:
                    flush(n)
                    toks.append(Tok("id", "ICON_ITEMS_OF_UI_ICONS", n))
                    toks.append(Tok("op", ",", n))
                chunk.append("")
            else:
                chunk.append(line)
        flush(len(lines))
        del depth
        self.files[name] = self.top_level(toks, name)

    def expand(self, toks, local):
        mac = {"STRINGIFY": (["x"], cpp.tokenize("#x")), **local}
        names = {t.text for t in toks if t.kind == "id"} | {b.text for _, body in local.values() for b in body}
        for n in names:
            text = n in self.c.macros and self.c.macros[n][0][0] is None and self.c.macros[n][0][1].startswith('"')
            if n not in mac and (TEXT_MACROS.match(n) or text) and n in self.c.macros:
                params, body, _ = self.c.macros[n][0]
                if params is not None or body:
                    mac[n] = (params, cpp.tokenize(body))
                    for b in mac[n][1]:
                        if b.text in self.c.macros and b.text not in mac and TEXT_MACROS.match(b.text):
                            p2, b2, _ = self.c.macros[b.text][0]
                            mac[b.text] = (p2, cpp.tokenize(b2))
        return cpp.expand(toks, mac)

    def top_level(self, toks, file):
        """[("func", Func) | ("var", name, type tokens, array, init)] in order."""
        out, i, n = [], 0, len(toks)
        while i < n:
            t = toks[i].text
            if t == "namespace" or t == "}" or t == ";":
                if t == "namespace":
                    while toks[i].text != "{":
                        i += 1
                i += 1
                continue
            # One declaration: to `;` at depth 0, or through a function's body.
            j, depth, brace = i, 0, None
            while True:
                x = toks[j]
                if x.kind == "op" and x.text in "({[":
                    if x.text == "{" and depth == 0 and brace is None:
                        brace = j
                    depth += 1
                elif x.kind == "op" and x.text in ")}]":
                    depth -= 1
                    if depth == 0 and x.text == "}" and j + 1 < n and toks[j + 1].text != ";" and brace is not None \
                            and toks[brace - 1].text in (")", "const"):
                        break
                elif x.text == ";" and depth == 0:
                    break
                j += 1
            decl = toks[i:j + 1]
            self.declaration(decl, brace - i if brace is not None else None, file, out)
            i = j + 1
        return out

    def declaration(self, d, brace, file, out):
        first = d[0].text
        if first == "using" and any(x.text == "=" for x in d):
            k = next(k for k, x in enumerate(d) if x.text == "=")
            self.aliases[d[k - 1].text] = "".join(x.text for x in d[k + 1:-1])
        if first in ("using", "enum", "struct", "BLI_STATIC_ASSERT", "typedef", "extern", "template"):
            if first == "struct" and brace is not None and not any(x.text == "=" for x in d):
                return
            if first != "struct":
                return
        paren = next((k for k, x in enumerate(d) if x.text == "("), len(d))
        if brace is not None and d[brace - 1].text == ")" and not any(x.text == "=" for x in d[:paren]):
            k = next(k for k, x in enumerate(d) if x.text == "(")
            name = d[k - 1].text
            args, _ = cpp.call_args(d, k + 1)
            params, defaults = [], {}
            for a in args:
                a = [x for x in a if x.text != "const" or x is a[0]]
                eq = next((k for k, x in enumerate(a) if x.text == "="), None)
                if eq is not None:
                    defaults[len(params)] = cpp.Parser(a[eq + 1:]).expr()
                    a = a[:eq]
                if not a or (len(a) == 1 and a[0].text == "void"):
                    continue
                last = a[-1].text if a[-1].kind == "id" and len([x for x in a if x.kind == "id"]) > 1 else None
                if last in ("BlenderRNA", "StructRNA", "PropertyRNA"):
                    last = None
                ty = "".join((" " if x.kind == "id" and p else "") + x.text for p, x in enumerate(a[:-1] if last else a))
                params.append((ty.strip(), last))
            ret = [x.text for x in d[:k - 1] if x.text not in ("static", "const")]
            f = Func(name, params, d[brace + 1:-1], d[0].text == "static", " ".join(ret), file)
            f.defaults = defaults
            self.funcs[(file, name)] = f
            if not f.static:
                self.funcs[name] = f
            out.append(("func", f))
            return
        eq = next((k for k, x in enumerate(d) if x.text == "=" or x.text == "{"), None)
        if eq is None or any(x.text == "(" for x in d[:eq]):
            return  # a prototype
        out.append(("var", d))

    # Expressions

    def const(self, name):
        """The Rust path of a constant, and its value; noted for consts.rs."""
        head = name.split("::")[0]
        if head in self.aliases and "::" in name:
            name = self.aliases[head] + name[len(head):]
        v = self.c.value(name, self.scope)
        if v is None or isinstance(v, str):
            raise Cant(f"constant {name}")
        e = self.c.find(name, self.scope) if name not in cpp.BUILTIN else None
        path = e[0] if e else name
        path = re.sub(r"^blender::", "", path)
        # A name in a namespace of which only the last part is used may mean several things.
        path = "::".join(ident(p) for p in path.split("::"))
        self.used[path] = v
        return path, v

    def value(self, e):
        def names(x):
            if x[0] == "name":
                yield x[1]
            for y in x[1:]:
                if isinstance(y, tuple):
                    yield from names(y)
                elif isinstance(y, list):
                    for z in y:
                        if isinstance(z, tuple):
                            yield from names(z)
        if any(n in self.vars for n in names(e)):
            raise Unknown("depends on a variable")
        return self.c.eval(e, self.scope, self.local_values)

    def member(self, e):
        """A member of a table's row: (Rust text, C type), or None."""
        x = e[1] if e[0] == "member" else None
        if e[0] == "member" and x[0] in ("name", "index"):
            if x[0] == "index" and x[1][0] == "name" and x[2] == ("name", self.index):
                row = self.row
                st = self.vars.get(row)
            elif x[0] == "name":
                row, st = ident(x[1]), self.vars.get(x[1])
            else:
                return None
            for f, ty in STRUCTS.get(st or "", ()):
                if f == e[3]:
                    return f"{row}.{ident(f)}", ty
        return None

    def int_expr(self, e, ty):
        """A whole number of Rust type `ty` (i16, i32, i64, u32), by name where it has one."""
        k = e[0]
        if k == "paren":
            return self.int_expr(e[1], ty)
        m = self.member(e)
        if m:
            own = "i64" if m[1] == "int64_t" else "i32"
            return m[0] if own == ty else f"({m[0]} as {ty})"
        if k == "call" and e[1][0] == "name" and self.returns_int(e[1][1]):
            return f"{e[1][1]}()" if ty == "i32" else f"{ty}::from({e[1][1]}())"
        if k in ("cast", "construct") or (k == "call" and e[1][0] == "name"):
            inner = e[2] if k == "cast" else (e[2][0] if e[2] else ("num", "0"))
            name = e[1] if k != "call" else e[1][1]
            if k == "call" and name in self.known:
                raise Cant(f"call {name} in a number")
            if name in ("int", "uint", "short", "char", "int64_t", "uint8_t", "uint32_t") or name in FLAG_TYPES or \
                    re.match(r"(\w+::)*e?[A-Z]\w*$", name):
                return self.int_expr(inner, ty)
        if k == "name":
            if e[1] in self.vars:
                t = self.vars[e[1]]
                if t == "bool":
                    return f"{ty}::from({ident(e[1])})"
                return ident(e[1]) if t == ty else f"({ident(e[1])} as {ty})"
            path, v = self.const(e[1])
            if isinstance(v, bool):
                return str(int(v))
            if isinstance(v, float):
                return str(int(v))
            own = const_type(path, v)
            if path in RNA_NAMES:
                own = FLAG_TYPES.get(RNA_NAMES[path], RNA_NAMES[path])
                own = {"PropertyUnit": "i32", "StringPropertySearchFlag": "i32"}.get(own, own)
            if own == ty:
                return path
            if ty == "i64" and v < 0:
                return str(int(v))
            return f"{path} as {ty}" if not self.in_bin else f"({path} as {ty})"
        if k == "bin" and e[1] in ("|", "&", "+", "-", "*", "<<", ">>"):
            old, self.in_bin = self.in_bin, True
            try:
                a = self.int_expr(e[2], ty)
                b = self.int_expr(e[3], "i32" if e[1] in ("<<", ">>") else ty)
            finally:
                self.in_bin = old
            for x, sub in ((e[2], "a"), (e[3], "b")):
                if x[0] == "bin" or (x[0] == "paren" and x[1][0] == "bin"):
                    if sub == "a":
                        a = a if e[1] == "|" and "|" in a and "<<" not in a else f"({a})"
                    else:
                        b = f"({b})"
            text = f"{a} {e[1]} {b}"
            try:
                v = self.value(e)
            except Unknown:
                return text
            # The same bits mean another number in a wider type.
            return str(int(v)) if ty == "i64" and v < 0 else text
        if k == "un" and e[1] in ("-", "~"):
            if e[2][0] == "num":
                return "-" + self.int_expr(e[2], ty)
            old, self.in_bin = self.in_bin, True
            x = self.int_expr(e[2], ty)
            self.in_bin = old
            if e[2][0] == "paren":
                x = f"({x})"
            return ("-" if e[1] == "-" else "!") + x
        if k == "cond":
            return f"if {self.bool_expr(e[1])} {{ {self.int_expr(e[2], ty)} }} else {{ {self.int_expr(e[3], ty)} }}"
        try:
            v = self.value(e)
        except Unknown as u:
            raise Cant(f"number {u}")
        if isinstance(v, (str, type(None))):
            raise Cant(f"number {e}")
        return str(int(v))

    def returns_int(self, name):
        f = self.funcs.get((self.file, name))
        return f is not None and f.ret == "int"

    def float_expr(self, e, ty):
        if e[0] == "call" and e[1][0] == "name" and self.returns_int(e[1][1]):
            return f"{ty}::from({e[1][1]}())"
        if e[0] == "name" and e[1] in self.vars:
            t = self.vars[e[1]]
            return ident(e[1]) if t == ty else f"{ident(e[1])} as {ty}"
        if e[0] == "name" and e[1] not in ("FLT_MAX", "INT_MAX", "INT_MIN", "FLT_MIN", "FLT_EPSILON"):
            path, v = self.const(e[1])
            own = const_type(path, v)
            return path if own == ty else f"{path} as {ty}"
        if e[0] == "cond":
            return f"if {self.bool_expr(e[1])} {{ {self.float_expr(e[2], ty)} }} else {{ {self.float_expr(e[3], ty)} }}"
        try:
            v = self.value(e)
        except Unknown as u:
            raise Cant(f"float {u}")
        if v in (cpp.BUILTIN["FLT_MAX"], -cpp.BUILTIN["FLT_MAX"]):
            t = ("-" if v < 0 else "") + "f32::MAX"
            return t if ty == "f32" else ("-" if v < 0 else "") + "FLT_MAX"
        if v in (2**31 - 1, -2**31) and ty == "f64":
            return "f64::from(i32::MAX)" if v > 0 else "f64::from(i32::MIN)"
        return float_text(v, ty == "f32" or isinstance(v, cpp.F32))

    def bool_expr(self, e):
        k = e[0]
        if k == "paren":
            return self.bool_expr(e[1])
        if k == "name" and e[1] in self.vars:
            t = self.vars[e[1]]
            n = ident(e[1])
            return n if t == "bool" else f"{n}.is_some()" if t.startswith("Option") else f"{n} != 0"
        if k == "call" and e[1][0] == "member" and e[1][3] == "endswith" and e[1][1][0] == "call":
            return f"{self.str_expr(e[1][1][2][0], False)}.ends_with({self.str_expr(e[2][0], False)})"
        if k == "un" and e[1] == "!":
            return "!" + self.bool_expr(e[2])
        if k == "bin" and e[1] in ("&&", "||"):
            return f"{self.bool_expr(e[2])} {e[1]} {self.bool_expr(e[3])}"
        if k == "bin" and e[1] in ("==", "!=", "<", ">", "<=", ">="):
            a, b = e[2], e[3]
            if a[0] == b[0] == "name" and "PropertyType" in (self.vars.get(a[1]), self.vars.get(b[1])):
                return f"{ident(a[1])} {e[1]} {ident(b[1])}"
            if ("name", "nullptr") in (a, b):
                x = a if b == ("name", "nullptr") else b
                if x[0] == "name" and self.vars.get(x[1], "").startswith("Option"):
                    return f"{ident(x[1])}.is_{'none' if e[1] == '==' else 'some'}()"
                raise Cant("comparison with null")
            for x, y in ((a, b), (b, a)):
                if y[0] == "name" and y[1] in ("true", "false") and x[0] == "name" and self.vars.get(x[1]) == "bool":
                    yes = (y[1] == "true") == (e[1] == "==")
                    return ("" if yes else "!") + ident(x[1])
            old, self.in_bin = self.in_bin, True
            t = f"{self.int_expr(a, 'i32')} {e[1]} {self.int_expr(b, 'i32')}"
            self.in_bin = old
            return t
        if k == "bin" and e[1] == "&":
            return f"{self.int_expr(e, 'i32')} != 0"
        try:
            return "true" if self.value(e) else "false"
        except Unknown as u:
            raise Cant(f"bool {u}")

    def str_expr(self, e, nullable):
        k = e[0]
        if k == "paren":
            return self.str_expr(e[1], nullable)
        if k == "cond":
            a, b = self.str_expr(e[2], nullable), self.str_expr(e[3], nullable)
            return f"if {self.bool_expr(e[1])} {{ {a} }} else {{ {b} }}"
        if k == "name" and e[1] in self.vars:
            t, n = self.vars[e[1]], ident(e[1])
            if t == "&'static str":
                return f"Some({n})" if nullable else n
            if t == "Option<&'static str>":
                return n if nullable else f'{n}.unwrap_or("")'
            raise Cant(f"string {e[1]}")
        m = self.member(e)
        if m and m[1] == "const char *":
            return f"Some({m[0]})" if nullable else m[0]
        try:
            v = self.value(e)
        except Unknown as u:
            raise Cant(f"string {u}")
        if v is None:
            return "None" if nullable else '""'
        if not isinstance(v, str):
            raise Cant(f"string {e}")
        return f"Some({rust_str(v)})" if nullable else rust_str(v)

    def array_expr(self, e, ty):
        """A `const T *` argument: an array by name, or none."""
        if e[0] == "name":
            if e[1] in ("nullptr", "NULL"):
                return {"f32": "NO_FLOATS", "i32": "NO_INTS", "bool": "NO_BOOLS"}[ty]
            if self.vars.get(e[1]) == f"&'static [{ty}]" or self.tables.get(e[1]) == ty:
                return ident(e[1])
        raise Cant(f"array {e}")

    def arg(self, e, ctype, nullable):
        t = re.sub(r"\b(const|struct)\b", "", ctype).strip()
        t = re.sub(r"\s*\*\s*\w*$", "*", t) if "*" in t else t
        if "char*" in t.replace(" ", ""):
            return self.str_expr(e, nullable)
        if "EnumPropertyItem*" in t.replace(" ", ""):
            if e[0] == "name" and (e[1] in self.vars or self.tables.get(e[1]) == "items"):
                return ident(e[1])
            if e[0] == "paren":
                return self.arg(e[1], ctype, nullable)
            if e[0] == "cond":
                a, b = self.arg(e[2], ctype, nullable), self.arg(e[3], ctype, nullable)
                return f"if {self.bool_expr(e[1])} {{ {a} }} else {{ {b} }}"
            raise Cant(f"items {e}")
        for p, r in (("StructRNA*", "srna"), ("PropertyRNA*", "prop"), ("FunctionRNA*", "func"),
                     ("StructOrFunctionRNA*", "cont")):
            if t.replace(" ", "") == p:
                if e[0] == "name" and e[1] in self.vars:
                    n = ident(e[1])
                    return f"{n}.into()" if r == "cont" and self.vars[e[1]] != "Cont" and self.into else n
                if e[0] == "call":
                    # What the original nests in a call is defined in a statement of its own first.
                    name = f"{r}_{len(self.pre)}" if self.pre else r if r not in self.vars else "ret"
                    into, self.into = self.into, False
                    self.pre.append(f"let {name} = {self.call(e)};\n")
                    self.into = into
                    return name
                raise Cant(f"{p} {e}")
        if "*" in t or "[" in t:
            base = t.split("*")[0].split(" ")[0].strip()
            if "[" in t or base in ("float", "int", "bool"):
                if "length" in t or "[" in t:
                    return "&[]" if e == ("name", "nullptr") else self.array_expr(e, "i32")
                return self.array_expr(e, {"float": "f32", "int": "i32", "bool": "bool"}[base])
        t = t.split(" ")[0] if " " in t and t.split(" ")[0] != "unsigned" else t
        if re.match(r"(\w+::)*e?[A-Z]\w*$", t) and t not in SYMBOLIC and t not in FLAG_TYPES:
            return self.int_expr(e, "i32")
        if t in SYMBOLIC:
            if e[0] == "name":
                return e[1]
            raise Cant(f"{t} {e}")
        if t in FLAG_TYPES:
            return self.flag_expr(e, FLAG_TYPES[t])
        if t == "bool":
            return self.bool_expr(e)
        if t in ("float", "double"):
            return self.float_expr(e, "f32" if t == "float" else "f64")
        if t in ("int", "short", "uint", "int64_t", "uint64_t", "unsigned int"):
            return self.int_expr(e, {"int64_t": "i64", "uint64_t": "i64", "uint": "i32"}.get(t, "i32"))
        raise Cant(f"argument type {ctype}")

    def flag_expr(self, e, ty):
        """Flags of RNA itself, whose names the crate `rna` has."""
        if e[0] == "paren":
            return self.flag_expr(e[1], ty)
        m = self.member(e)
        if m:
            return m[0]
        if e[0] == "name":
            if e[1] in self.vars:
                return ident(e[1])
            if re.match(r"(PROP|PARM|STRUCT|FUNC|PROPOVERRIDE)_\w+$", e[1]):
                return e[1]
        if e[0] == "bin" and e[1] == "|":
            return f"{self.flag_expr(e[2], ty)} | {self.flag_expr(e[3], ty)}"
        if e[0] in ("call", "cast", "construct"):
            inner = e[2] if e[0] == "cast" else e[2][0]
            return self.flag_expr(inner, ty)
        if e[0] == "num":
            return e[1]
        if e[0] == "un" and e[1] == "~":
            return f"!({self.flag_expr(e[2], ty)})"
        if e[0] == "cond":
            return f"if {self.bool_expr(e[1])} {{ {self.flag_expr(e[2], ty)} }} else {{ {self.flag_expr(e[3], ty)} }}"
        raise Cant(f"flags {e}")

    def call(self, e):
        if e[1][0] != "name":
            raise Cant(f"call {e[1]}")
        f, args = e[1][1], e[2]
        if f in HAND_FUNCS:
            return f"{f}(brna, {', '.join(ident(a[1]) for a in args)})"
        if f in self.vars:
            return f"{f}({', '.join(ident(a[1]) for a in args)})"
        if f in self.api and (self.file, f) not in self.funcs and f not in self.funcs:
            params = self.api[f]
            name = re.sub(r"^RNA_", "", f)
            out = []
            for n, (p, a) in enumerate(zip(params, args)):
                if "BlenderRNA *" in p:
                    continue
                null = bool(ALL_NULLABLE.match(f)) or n in NULLABLE.get(f, ())
                out.append(ident(a[1]) if f == "RNA_def_property" and n == 2 and a[0] == "name" else self.arg(a, p, null))
            if f == "RNA_def_struct_name_property" and len(args) == 3:
                name += "_replace"
                out.pop()
            return f"brna.{name}({', '.join(out)})"
        if f in ("RNA_define_verify_sdna", "RNA_define_animate_sdna", "RNA_define_lib_overridable"):
            return f"brna.{f[4:]}({self.bool_expr(args[0])})"
        if f == "RNA_define_fallback_property_update":
            return f"brna.define_fallback_property_update({self.int_expr(args[0], 'i32')}, {self.str_expr(args[1], True)})"
        if f == "define":  # a function of rna_def_nodes
            func = f"Some({args[2][1]})" if len(args) > 2 else "None"
            return f"define_node(brna, {self.str_expr(args[0], False)}, {self.str_expr(args[1], False)}, {func})"
        g = self.funcs.get((self.file, f)) or self.funcs.get(f)
        if g is None:
            raise Cant(f"function {f}")
        out, self.into = ["brna"], True
        args = args + [g.defaults[n] for n in range(len(args), len(g.params))]
        for n, ((ty, _), a) in enumerate(zip(g.params, args)):
            if ty.startswith("BlenderRNA"):
                continue
            out.append(self.arg(a, ty, n in g.nullable))
        self.into = False
        return f"{func_name(f)}({', '.join(out)})"

    # Statements

    def param_type(self, ty, nullable):
        t = re.sub(r"\b(const|struct)\b", "", ty).strip().replace(" ", "")
        table = {"StructRNA*": "StructId", "PropertyRNA*": "PropId", "FunctionRNA*": "FuncId", "bool": "bool",
                 "StructOrFunctionRNA*": "Cont", "EnumPropertyItem*": "&'static [EnumPropertyItem]", "int": "i32",
                 "short": "i32", "float": "f32", "double": "f64", "int64_t": "i64", "uint": "i32",
                 "PropertySubType": "i32", "PropertyFlag": "u32", "PropertyType": "PropertyType",
                 "float*": "&'static [f32]", "int*": "&'static [i32]", "bool*": "&'static [bool]"}
        if t == "char*":
            return "Option<&'static str>" if nullable else "&'static str"
        if t in table:
            return table[t]
        if re.match(r"(\w+::)*e?[A-Z]\w*$", t):
            return "i32"
        raise Cant(f"parameter type {ty}")

    def function(self, f):
        self.file, self.scope = f.file, ["blender"]
        self.vars, self.local_values, self.in_bin, self.into = {}, {}, False, False
        self.index, self.row, self.pre = None, None, []
        self.known = {n for n in self.funcs if isinstance(n, str)} | {n[1] for n in self.funcs if n[0] == f.file}
        params = ["brna: &mut BlenderRna"]
        for n, (ty, name) in enumerate(f.params):
            if ty.startswith("BlenderRNA"):
                continue
            t = self.param_type(ty, n in f.nullable)
            if name:
                self.vars[name] = t
            params.append(f"{ident(name) if name else '_'}: {t}")
        ret = {"void": "", "StructRNA *": " -> StructId", "PropertyRNA *": " -> PropId"}.get(f.ret)
        if ret is None:
            raise Cant(f"returns {f.ret}")
        # A parameter that is assigned to must be `mut`.
        assigned = {f.body[k].text for k in range(len(f.body) - 1) if f.body[k + 1].text in ("=", "&=", "|=")}
        params = [("mut " if p.split(":")[0] in assigned else "") + p for p in params]
        body = self.block(cpp.Parser(f.body), "    ")
        vis = "" if f.static else "pub "
        return f"{vis}fn {func_name(f.name)}({', '.join(params)}){ret} {{\n{body}}}\n"

    def block(self, p, ind):
        out = []
        while p.i < len(p.t) and p.peek() != "}":
            s = self.statement(p, ind)
            if s:
                out.append(s)
        return "".join(out)

    def body(self, p, ind):
        if p.accept("{"):
            b = self.block(p, ind + "    ")
            p.want("}")
            return b
        return self.statement(p, ind + "    ")

    def statement(self, p, ind):
        s = self.statement_(p, ind)
        pre, self.pre = self.pre, []
        return "".join(ind + x for x in pre) + s

    def loop(self, p, ind):
        """The loops tables are gone through with, and those over a fixed range."""
        p.next()
        p.want("(")
        args, j = cpp.call_args(p.t, p.i)
        head = [x for x in args[0]] if len(args) == 1 else []
        text = " ".join(x.text for x in head)
        p.i = j + 1
        saved = dict(self.vars), self.index, self.row
        m = re.match(r"const (\w+) & (\w+) : (\w+)$", text)
        n = re.match(r"(?:int |uint )?(\w+) = 0 ; (\w+) \[ (\w+) \] \. \w+ ; (\w+) \+\+$", text)
        q = re.match(r"int (\w+) = (\w+) ; \1 < (\w+) ; \1 \+\+$", text)
        if m:
            self.vars[m[2]] = m[1]
            head = f"for {m[2]} in {m[3]}"
        elif n and n[1] == n[3] == n[4]:
            self.index, self.row = n[1], "it"
            self.vars["it"] = self.tables.get(n[2])
            head = f"for it in {n[2]}"
        elif q:
            self.vars[q[1]] = "i32"
            lo, hi = (self.int_expr(("num", x) if x.isdigit() else ("name", x), "i32") for x in q.group(2, 3))
            head = f"for {q[1]} in {lo}..{hi}"
        else:
            raise Cant(f"loop {text[:60]}")
        b = self.body(p, ind)
        self.vars, self.index, self.row = saved
        return f"{ind}{head} {{\n{b}{ind}}}\n"

    def statement_(self, p, ind):
        t = p.peek()
        if t == ";":
            p.next()
            return ""
        if t == "{":
            p.next()
            saved = dict(self.vars)
            b = self.block(p, ind + "    ")
            p.want("}")
            self.vars = saved
            return f"{ind}{{\n{b}{ind}}}\n"
        if t == "if":
            p.next()
            p.want("(")
            c = p.expr()
            p.want(")")
            a = self.body(p, ind)
            if c[0] == "name" and self.vars.get(c[1]) == "Option<fn>":
                s = f"{ind}if let Some({c[1]}) = {c[1]} {{\n{a}{ind}}}"
            else:
                s = f"{ind}if {self.bool_expr(c)} {{\n{a}{ind}}}"
            if p.accept("else"):
                if p.peek() == "if":
                    s += " else " + self.statement(p, ind).lstrip()
                    return s
                s += f" else {{\n{self.body(p, ind)}{ind}}}"
            return s + "\n"
        if t == "switch":
            return self.switch(p, ind)
        if t == "return":
            p.next()
            if p.accept(";"):
                return f"{ind}return;\n"
            e = p.expr()
            p.want(";")
            return f"{ind}{self.call(e) if e[0] == 'call' else ident(e[1])}\n"
        if t == "for":
            return self.loop(p, ind)
        if t in ("while", "do", "constexpr", "struct"):
            raise Cant(f"{t} statement")
        if t in ("BLI_assert", "BLI_STATIC_ASSERT", "UNUSED_VARS", "BLI_assert_msg"):
            p.next()
            p.want("(")
            _, j = cpp.call_args(p.t, p.i)
            p.i = j + 1
            p.accept(";")
            return ""
        if self.is_declaration(p):
            return self.local(p, ind)
        e = p.expr()
        p.want(";")
        if e[0] == "call":
            return f"{ind}{self.call(e)};\n"
        if e[0] == "cast" and e[1] == "void" or (e[0] == "paren" and e[1][0] == "cast" and e[1][1] == "void"):
            return ""
        if e[0] == "assign":
            return self.assignment(e, ind)
        raise Cant(f"statement {str(e)[:60]}")

    def assignment(self, e, ind):
        _, op, a, b = e
        if a[0] == "member" and a[1][0] == "name" and self.vars.get(a[1][1]) == "PropId" and a[3] in ("subtype", "flag"):
            return f"{ind}brna.prop_mut({ident(a[1][1])}).{a[3]} {op} {self.flag_expr(b, 'i32')};\n"
        if a[0] != "name" or a[1] not in self.vars:
            raise Cant(f"assignment to {a}")
        t, n = self.vars[a[1]], ident(a[1])
        if b[0] == "call" and t in ("PropId", "StructId", "FuncId"):
            return f"{ind}{n} {op} {self.call(b)};\n"
        if b[0] == "cond" and t in ("PropId", "StructId", "FuncId"):
            a1, a2 = self.call(b[2]), self.call(b[3])
            return f"{ind}{n} = if {self.bool_expr(b[1])} {{ {a1} }} else {{ {a2} }};\n"
        if op == "=" and t in ("PropId", "StructId", "FuncId") and b[0] == "name":
            return f"{ind}{n} = {ident(b[1])};\n"
        if t in ("i32", "i64", "u32"):
            return f"{ind}{n} {op} {self.int_expr(b, t)};\n"
        if t == "f32":
            return f"{ind}{n} {op} {self.float_expr(b, t)};\n"
        if t == "&'static str":
            return f"{ind}{n} = {self.str_expr(b, False)};\n"
        if t == "Option<&'static str>":
            return f"{ind}{n} = {self.str_expr(b, True)};\n"
        raise Cant(f"assignment to a {t}")

    @staticmethod
    def is_declaration(p):
        j = 0
        while p.peek(j) in ("static", "const", "unsigned", "struct"):
            j += 1
        if j:
            return True
        if p.kind(0) != "id":
            return False
        j = 1
        while p.peek(j) == "::" and p.kind(j + 1) == "id":
            j += 2
        while p.peek(j) == "*":
            j += 1
        return p.kind(j) == "id" and p.peek(j + 1) in ("=", ";", ",", "[", "{")

    def local(self, p, ind):
        """A declaration: variables, or a table."""
        start, depth = p.i, 0
        while not (p.peek() == ";" and depth == 0):
            x = p.next()
            if x.kind == "op":
                depth += (x.text in "({[") - (x.text in ")}]")
        d = p.t[start:p.i]
        p.next()
        table = self.table(d, ind, False)
        if table is not None:
            return table
        k = 0
        while d[k].text in ("static", "const", "struct", "unsigned"):
            k += 1
        ty = d[k].text
        k += 1
        while d[k].text == "::":
            ty += "::" + d[k + 1].text
            k += 2
        out, q = "", cpp.Parser(d[k:])
        while q.i < len(q.t):
            ptr = q.accept("*")
            q.accept("const")
            name = q.next().text
            t = {"PropertyRNA": "PropId", "StructRNA": "StructId", "FunctionRNA": "FuncId"}.get(ty) if ptr else None
            if ty == "char" and ptr:
                t = "Option<&'static str>"
            t = t or {"int": "i32", "bool": "bool", "float": "f32", "short": "i32", "int64_t": "i64",
                      "PropertySubType": "i32", "PropertyFlag": "u32", "uint": "i32"}.get(ty)
            if ty == "EnumPropertyItem" and ptr:
                t = "&'static [EnumPropertyItem]"
            if ty in STRUCTS and ptr and q.accept("="):
                e = q.init()
                if e[0] == "un" and e[1] == "&" and e[2][0] == "index" and e[2][2] == ("name", self.index):
                    self.vars[name] = ty
                    out += f"{ind}let {ident(name)} = {self.row};\n"
                    continue
                raise Cant(f"{ty} {name}")
            if ty == "CollectionDefFunc" and ptr and q.accept("="):
                self.vars[name] = "Option<fn>"
                out += f"{ind}let {name} = {self.member(q.init())[0]};\n"
                continue
            if t is None:
                raise Cant(f"variable of type {ty}")
            if q.accept("="):
                e = q.init()
                self.vars[name] = t
                if e[0] == "call" and t in ("PropId", "StructId", "FuncId"):
                    v = self.call(e)
                elif t == "Option<&'static str>":
                    v = self.str_expr(e, True)
                    if v.startswith("Some(") and "if " not in v:
                        self.vars[name], v = "&'static str", v[5:-1]
                        t = "&'static str"
                elif t == "bool":
                    v = self.bool_expr(e)
                elif t == "f32":
                    v = self.float_expr(e, t)
                elif t.startswith("&"):
                    v = self.arg(e, "const EnumPropertyItem *", False)
                else:
                    v = self.int_expr(e, t)
                out += f"{ind}let mut {ident(name)}: {t} = {v};\n"
            else:
                self.vars[name] = t
                out += f"{ind}let mut {ident(name)}: {t};\n"
            if not q.accept(","):
                break
        return out

    def switch(self, p, ind):
        p.next()
        p.want("(")
        e = p.expr()
        p.want(")")
        p.want("{")
        symbolic = e[0] == "name" and self.vars.get(e[1]) == "PropertyType"
        s, default = f"{ind}match {ident(e[1]) if symbolic else self.int_expr(e, 'i32')} {{\n", False
        while not p.accept("}"):
            labels = []
            while p.peek() in ("case", "default"):
                if p.next().text == "default":
                    labels, default = ["_"], True
                else:
                    label = p.binary(0)
                    labels.append(label[1] if symbolic else self.int_expr(label, "i32"))
                p.want(":")
            braces = p.accept("{")
            b, ended = "", False
            while p.peek() not in ("case", "default", "}"):
                if p.accept("break"):
                    p.want(";")
                    ended = True
                    break
                b += self.statement(p, ind + "        ")
            if braces:
                p.want("}")
                if p.accept("break"):
                    p.want(";")
                    ended = True
            if not ended and p.peek() != "}" and "return" not in b:
                raise Cant("a case that falls through")
            if "_" in labels:
                labels = ["_"]
            s += f"{ind}    {' | '.join(labels)} => {{\n{b}{ind}    }}\n"
        if not default:
            s += f"{ind}    _ => {{}}\n"
        return s + f"{ind}}}\n"

    # Tables

    def icons(self):
        """The icons of UI_icons.hh but the blank ones: (number, name)."""
        with open(os.path.join(self.src, "source/blender/editors/include/UI_icons.hh"), encoding="utf-8") as f:
            names = re.findall(r"^\s*DEF_ICON(\w*)\((\w+)\)", cpp.strip_comments(f.read()), re.M)
        return [(n, name) for n, (kind, name) in enumerate(names) if kind != "_BLANK"]

    def items(self, e, ind):
        out = []
        for x in e[1]:
            if x == ("name", "ICON_ITEMS_OF_UI_ICONS"):
                out.extend(f"{ind}    item({n}, {rust_str(name)}, 0, {rust_str(name)}, \"\"),\n"
                           for n, name in self.icons())
                continue
            if x[0] == "name" and self.tables.get(x[1]) == "item":
                out.append(f"{ind}    {x[1]},\n")
                continue
            if x[0] == "index" and x[1][0] == "name":
                raise Cant("an item of another table")
            if x[0] == "init" and len(x[1]) == 0 or x == ("init", [("num", "0")]):
                break
            if x[0] != "init" or len(x[1]) < 2:
                raise Cant(f"item {str(x)[:60]}")
            f = x[1] + [("num", "0"), ("name", "nullptr"), ("name", "nullptr")][len(x[1]) - 2:]
            if f[1] in (("name", "nullptr"), ("name", "NULL")):
                break  # the end of the list
            out.append(f"{ind}    {self.item(f)},\n")
        return "".join(out)

    def field(self, e, ty):
        if ty == "fn":
            return "None" if e == ("name", "nullptr") else f"Some({func_name(e[1])})"
        return self.arg(e, ty, False)

    def item(self, f):
        value = self.int_expr(f[0], "i32")
        ident_, icon = self.str_expr(f[1], False), self.int_expr(f[2], "i32")
        name, descr = self.str_expr(f[3], True), self.str_expr(f[4], True)
        if name.startswith("Some(") and descr.startswith("Some("):
            return f"item({value}, {ident_}, {icon}, {name[5:-1]}, {descr[5:-1]})"
        return f"item_opt({value}, {ident_}, {icon}, {name}, {descr})"

    def table(self, d, ind, top):
        """`static const T name[] = {...}` or a single item or constant; None for anything else."""
        eq = next((k for k, x in enumerate(d) if x.text in ("=", "{")), None)
        if eq is None:
            return None
        head = [x.text for x in d[:eq]]
        static = "static" in head
        head = [x for x in head if x not in ("static", "const", "constexpr", "struct")]
        is_array = "[" in head
        if "*" in head or not head:
            return None
        ty = head[0]
        name = head[head.index("[") - 1] if is_array else head[-1]
        init = d[eq + 1:] if d[eq].text == "=" else d[eq:]
        if top and init and init[-1].text == ";":
            init = init[:-1]
        if not is_array and ty != "EnumPropertyItem" and not (top and ty in ("int", "float", "auto", "char")):
            return None
        e = cpp.Parser(init).init()
        # The callbacks use the files' own tables too.
        vis = "pub " if top and not static else "pub(crate) " if top else ""
        if ty in STRUCTS and is_array:
            self.tables[name] = ty
            rows = ""
            for x in e[1]:
                null = x[1][0] in (("name", "nullptr"), ("num", "0"), ("str", ['""']))
                if x[0] != "init" or null and ty != "MainCollectionDef" or x[1][0] == ("name", "nullptr"):
                    break
                f = x[1] + [("name", "nullptr")] * (len(STRUCTS[ty]) - len(x[1]))
                vals = [f"{ident(k)}: {self.field(v, t)}" for (k, t), v in zip(STRUCTS[ty], f)]
                rows += f"{ind}    {ty} {{ {', '.join(vals)} }},\n"
            return f"{ind}{vis}static {name}: &[{ty}] = &[\n{rows}{ind}];\n"
        if ty == "EnumPropertyItem":
            if e[0] != "init":
                raise Cant(f"table {name}")
            self.tables[name] = "items" if is_array else "item"
            self.vars.pop(name, None)
            if not is_array:
                f = e[1] + [("num", "0"), ("name", "nullptr"), ("name", "nullptr")][len(e[1]) - 2:]
                return f"{ind}const {name}: EnumPropertyItem = {self.item(f)};\n"
            return f"{ind}{vis}static {name}: &[EnumPropertyItem] = &[\n{self.items(e, ind)}{ind}];\n"
        if ty in ("float", "int", "bool") and is_array and e[0] == "init":
            t = {"float": "f32", "int": "i32", "bool": "bool"}[ty]
            self.tables[name] = t
            flat = []

            def walk(x):
                if x[0] == "init":
                    for y in x[1]:
                        walk(y)
                else:
                    flat.append(x)
            walk(e)
            vals = [self.float_expr(x, t) if t == "f32" else self.bool_expr(x) if t == "bool" else self.int_expr(x, t)
                    for x in flat]
            return f"{ind}{vis}static {name}: &[{t}] = &[{', '.join(vals)}];\n"
        if not top:
            raise Cant(f"table of {ty}")
        v = self.value(e)
        if isinstance(v, str):
            self.c.add(f"blender::{name}", "expr", (init, ["blender"], self.file))
            return ""
        self.c.add(f"blender::{name}", "expr", (init, ["blender"], self.file))
        return ""

    # Writing

    def nullable_params(self):
        """Which `const char *` parameters of the files' own functions are given null somewhere."""
        changed = True
        while changed:
            changed = False
            for key, f in list(self.funcs.items()):
                if not isinstance(key, tuple):
                    continue
                toks = f.body
                for k in range(len(toks) - 1):
                    if toks[k].kind != "id" or toks[k + 1].text != "(" or (k and toks[k - 1].text in (".", "->")):
                        continue
                    g = self.funcs.get((f.file, toks[k].text)) or self.funcs.get(toks[k].text)
                    if g is None:
                        continue
                    args, _ = cpp.call_args(toks, k + 2)
                    for n, a in enumerate(args):
                        own = {p[1] for m, p in enumerate(f.params) if m in f.nullable}
                        texts = {x.text for x in a}
                        if ("nullptr" in texts or (len(a) == 1 and a[0].text in own)) and n not in g.nullable:
                            g.nullable.add(n)
                            changed = True

    def write(self, file):
        path = os.path.join(HERE, "by_hand", file.replace(".cc", ".rs"))
        by_hand = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
        manual = set(re.findall(r"^(?:pub )?(?:fn|static|const) (\w+)", by_hand, re.M))
        text = open(os.path.join(self.dir, file), encoding="utf-8").read()
        notices = re.findall(r"SPDX-FileCopyrightText: .*", text[:600])
        licence = re.search(r"SPDX-License-Identifier: .*", text)[0]
        out = "".join(f"// {n.strip(' */')}\n" for n in notices)
        out += "// SPDX-FileCopyrightText: 2026 BlenderCraft authors\n//\n" + f"// {licence.strip(' */')}\n//\n"
        out += f"// Ported from source/blender/makesrna/intern/{file} (v5.3.1): the definitions, converted by\n"
        out += "// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).\n\n"
        out += "#[allow(clippy::wildcard_imports)]\nuse super::prelude::*;\n\n"
        done = 0
        self.file, self.scope, self.vars, self.local_values = file, ["blender"], {}, {}
        self.in_bin = self.into = False
        self.index = self.row = None
        self.known = {n for n in self.funcs if isinstance(n, str)}
        for it in self.files[file]:
            try:
                if it[0] == "func":
                    if func_name(it[1].name) in manual or it[1].name in IGNORED:
                        continue
                    out += self.function(it[1]) + "\n"
                    done += 1
                else:
                    d = it[1]
                    if any(x.text in manual for x in d[:12]):
                        continue
                    self.file, self.vars = file, {}
                    s = self.table(d, "", True)
                    if s is None:
                        raise Cant("variable " + " ".join(x.text for x in d[:8]))
                    out += s + ("\n" if s else "")
            except (Cant, Unknown, SyntaxError, IndexError, KeyError, TypeError, StopIteration) as err:
                name = it[1].name if it[0] == "func" else " ".join(x.text for x in it[1][:8])
                self.problems.append((file, name, f"{type(err).__name__}: {err}"))
        if by_hand:
            out += "// By hand (tools/by_hand).\n\n" + re.sub(r"\A(//.*\n)*\n*", "", by_hand)
        with open(os.path.join(OUT, "define", file.replace(".cc", ".rs")), "w", encoding="utf-8", newline="\n") as f:
            # An argument needs no brackets of its own.
            f.write(re.sub(r", \((\w+ as \w+)\)([,)])", r", \1\2", out.rstrip("\n")) + "\n")
        return done

    def write_consts(self):
        # Constants the files converted by hand use as well.
        for d in ("define", "runtime", "tools/by_hand"):
            base = os.path.join(OUT if d != "tools/by_hand" else os.path.join(HERE, ".."), d)
            if not os.path.isdir(base):
                continue
            for n in os.listdir(base):
                if d == "define" and n != "node_ui_text.rs":
                    continue
                t = re.sub(r"//.*", "", open(os.path.join(base, n), encoding="utf-8").read())
                names = set(re.findall(r"\bconsts::((?:\w+::)*\w+)", t))
                for w in names | set(re.findall(r"\b((?:\w+::)*[A-Z][A-Z0-9]+_\w+)\b", t)):
                    try:
                        v = self.c.value(w.replace("_::", "::"), ["blender"])
                    except Unknown:
                        continue
                    if isinstance(v, (int, float)) and w not in RNA_NAMES:
                        self.used.setdefault(w.removeprefix("consts::"), v)
        tree = {}
        for path, v in sorted(self.used.items()):
            if path in RNA_NAMES or path in ("true", "false"):
                continue
            node = tree
            *mods, last = path.split("::")
            for m in mods:
                node = node.setdefault(m, {})
            node[last] = v

        def emit(node, ind):
            s = ""
            for k, v in node.items():
                if isinstance(v, dict):
                    s += f"{ind}pub mod {k} {{\n{emit(v, ind + '    ')}{ind}}}\n"
                elif isinstance(v, float):
                    t = "f32" if isinstance(v, cpp.F32) else "f64"
                    s += f"{ind}pub const {k}: {t} = {float_text(v, t == 'f32')};\n"
                else:
                    s += f"{ind}pub const {k}: {const_type(k, v)} = {int(v)};\n"
            return s
        with open(os.path.join(OUT, "consts.rs"), "w", encoding="utf-8", newline="\n") as f:
            f.write("""// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2002-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Values of enums, macros and constants of the original's headers (source/blender, v5.3.1), as the
// definitions use them. Written by tools/convert.py; run it again rather than change it.

//! The constants the definitions use, under the original's names and namespaces.

#![allow(non_upper_case_globals, non_snake_case, missing_docs)]
#![allow(clippy::approx_constant, clippy::excessive_precision)]

""" + emit(tree, ""))


# The names the crate `rna` has, with their types.
RNA_NAMES = dict(re.findall(r"^pub const (\w+): (\w+)", open(os.path.join(HERE, "../../rna/src/types.rs"),
                                                          encoding="utf-8").read(), re.M)) | {"ICON_DOT": "i32"}


def const_type(path, v):
    if isinstance(v, cpp.F32):
        return "f32"
    if isinstance(v, float):
        return "f64"
    return "i32" if -2**31 <= v < 2**31 else "i64"


def func_name(n):
    return ident(re.sub(r"^RNA_", "", n))


def main():
    src, cache, *only = sys.argv[1:]
    consts = cpp.Constants.load(src, cache)
    import dna_defaults
    consts.member_size = dna_defaults.Defaults(src, consts).member_size
    c = Converter(src, consts)
    files = sorted(n for n in os.listdir(c.dir) if re.match(r"rna_\w+\.cc$", n) and n not in NOT_DEFINITIONS)
    for n in files:
        c.read(n)
    c.nullable_params()
    # Arrays of rna_define.cc.
    c.tables.update({n: "i32" for n in ("rna_matrix_dimsize_3x3", "rna_matrix_dimsize_4x4", "rna_matrix_dimsize_4x2")})
    c.tables.update({n: "f32" for n in ("rna_default_quaternion", "rna_default_axis_angle", "rna_default_scale_3d")})
    c.tables.update(HAND_TABLES)
    # Tables first: a file may use another's.
    for n in files:
        for it in c.files[n]:
            if it[0] == "var":
                head = [x.text for x in it[1][:12]]
                if "EnumPropertyItem" in head:
                    k = head.index("EnumPropertyItem")
                    if k + 1 < len(head):
                        c.tables[head[k + 1]] = "items" if k + 2 < len(head) and head[k + 2] == "[" else "item"
    os.makedirs(os.path.join(OUT, "define"), exist_ok=True)
    total = 0
    for n in only or files:
        total += c.write(n)
    if not only:
        c.index = c.row = None
        convert_node_rna.write(c)
    c.write_consts()
    print(f"{total} functions converted, {len(c.used)} constants, {len(c.problems)} definitions need a hand:")
    for p in c.problems:
        print("  ", *p)


if __name__ == "__main__":
    main()
