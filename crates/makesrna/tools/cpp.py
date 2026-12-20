# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Just enough C++ for the converter: a preprocessor, a tokenizer, an expression parser, and the
values of the constants (enums, macros, constexpr) of the original's headers."""

import math
import os
import pickle
import re
import struct
import sys

sys.setrecursionlimit(20000)

# What the official builds are configured with (bpy.app.build_options of 5.3.1).
DEFINES = {
    "__cplusplus", "NDEBUG", "WITH_PYTHON", "WITH_OPENVDB", "WITH_OPENVDB_BLOSC", "WITH_FLUID",
    "WITH_IMAGE_OPENJPEG", "WITH_IMAGE_CINEON", "WITH_IMAGE_WEBP", "WITH_IMAGE_OPENEXR", "WITH_FFMPEG",
    "WITH_FREESTYLE", "WITH_INTERNATIONAL", "WITH_CYCLES", "WITH_INPUT_NDOF", "WITH_USD", "WITH_AUDASPACE",
    "WITH_OPENSUBDIV", "WITH_BULLET", "WITH_XR_OPENXR", "WITH_OPENCOLORIO", "WITH_TBB",
    "WIN32", "_WIN32", "_WIN64",
}

TOKEN = re.compile(
    r'''(?P<ws>[ \t\r\f]+|\\\n)|(?P<nl>\n)
    |(?P<raw>R"\((?:.|\n)*?\)")
    |(?P<str>(?:u8)?"(?:\\.|[^"\\\n])*")
    |(?P<chr>'(?:\\.|[^'\\])+')
    |(?P<num>0[xX][0-9a-fA-F']+[uUlL]*|(?:\d[\d']*\.?\d*|\.\d+)(?:[eE][+-]?\d+)?[fFuUlL]*)
    |(?P<id>[A-Za-z_]\w*)
    |(?P<op>\.\.\.|<<=|>>=|::|->|\+\+|--|<<|>>|<=|>=|==|!=|&&|\|\||\+=|-=|\*=|/=|%=|&=|\|=|\^=|\#\#|[-+*/%&|^~!<>=?:;,.(){}\[\]\#@])''',
    re.X,
)


class Tok:
    __slots__ = ("kind", "text", "line", "sp")

    def __init__(self, kind, text, line=0, sp=False):
        self.kind, self.text, self.line, self.sp = kind, text, line, sp

    def __repr__(self):
        return self.text


def strip_comments(t):
    out, i, n = [], 0, len(t)
    pat = re.compile(r'/\*|//|R"\(|["\']')
    while i < n:
        m = pat.search(t, i)
        if not m:
            out.append(t[i:])
            break
        out.append(t[i:m.start()])
        i = m.start()
        c = m.group()
        if c == "/*":
            j = t.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append("\n" * t.count("\n", i, j) or " ")
        elif c == "//":
            j = t.find("\n", i)
            j = n if j < 0 else j
        elif c == 'R"(':
            j = t.find(')"', i) + 2
            out.append(t[i:j])
        else:
            if c == "'" and i and t[i - 1].isalnum():  # 1'000
                out.append(c)
                i += 1
                continue
            j = i + 1
            while j < n and t[j] != c and t[j] != "\n":
                j += 2 if t[j] == "\\" else 1
            j += 1
            out.append(t[i:j])
        i = j
    return "".join(out)


def tokenize(t, line=1):
    out, i, n, sp = [], 0, len(t), False
    while i < n:
        m = TOKEN.match(t, i)
        if not m:
            i += 1
            continue
        k, s = m.lastgroup, m.group()
        if k in ("ws", "nl"):
            sp = True
        else:
            out.append(Tok("str" if k == "raw" else k, s, line, sp))
            sp = False
        line += s.count("\n")
        i = m.end()
    return out


def _cond(e, defs, macros):
    e = re.sub(r"defined\s*\(?\s*(\w+)\s*\)?", lambda m: " 1 " if m[1] in defs or m[1] in macros else " 0 ", e)
    e = e.replace("&&", " and ").replace("||", " or ")
    e = re.sub(r"!(?!=)", " not ", e)
    e = re.sub(r"\b([A-Za-z_]\w*)\b", lambda m: m[1] if m[1] in ("and", "or", "not") else "0", e)
    try:
        return bool(eval(e, {"__builtins__": {}}))
    except Exception:
        return False


def preprocess(text, defs, macros=None):
    """Evaluates conditionals. Returns the text (directives other than define, undef and include
    blanked) and the macros defined: [(line, name, params, body)]."""
    lines, out, stack, defines, i = strip_comments(text).split("\n"), [], [], [], 0
    macros = macros if macros is not None else {}
    while i < len(lines):
        raw, n = lines[i], 1
        while lines[i + n - 1].rstrip().endswith("\\") and i + n < len(lines):
            n += 1
        live = all(s[0] for s in stack)
        if not re.match(r"\s*#\s*\w", raw):
            out.extend(lines[i + k] if live else "" for k in range(n))
            i += n
            continue
        body = " ".join(re.sub(r"\\$", "", lines[i + k].rstrip()) for k in range(n))
        m = re.match(r"\s*#\s*(\w+)\s*(.*)", body)
        d, a = m[1], m[2].strip()
        if d == "ifdef":
            v = a in defs or a in macros
            stack.append([v, v])
        elif d == "ifndef":
            v = not (a in defs or a in macros)
            stack.append([v, v])
        elif d == "if":
            v = _cond(a, defs, macros)
            stack.append([v, v])
        elif d == "elif" and stack:
            v = not stack[-1][1] and _cond(a, defs, macros)
            stack[-1] = [v, stack[-1][1] or v]
        elif d == "else" and stack:
            stack[-1] = [not stack[-1][1], True]
        elif d == "endif":
            if stack:
                stack.pop()
        elif live and d in ("define", "undef", "include"):
            if d == "define":
                mm = re.match(r"(\w+)(\(([^)]*)\))?\s*(.*)", a)
                params = [p.strip() for p in mm[3].split(",")] if mm[2] else None
                defines.append((i + 1, mm[1], params, mm[4]))
                macros[mm[1]] = (params, mm[4])
            out.append(f"#{d} {a}")
            out.extend([""] * (n - 1))
            i += n
            continue
        out.extend([""] * n)
        i += n
    return "\n".join(out), defines


def call_args(toks, j):
    """The arguments of a call whose `(` is before `j`; and the index of its `)`."""
    args, depth, cur = [], 0, []
    while True:
        a = toks[j]
        if a.kind == "op" and a.text in "([{":
            depth += 1
        elif a.kind == "op" and a.text in ")]}":
            if depth == 0:
                args.append(cur)
                return args, j
            depth -= 1
        elif a.text == "," and depth == 0:
            args.append(cur)
            cur = []
            j += 1
            continue
        cur.append(a)
        j += 1


def expand(toks, macros, hide=frozenset()):
    """Macro expansion of a token list, with # and ##. `macros`: name -> (params, token list)."""
    out, i = [], 0
    while i < len(toks):
        t = toks[i]
        mac = macros.get(t.text) if t.kind == "id" and t.text not in hide else None
        if mac is None or (mac[0] is not None and (i + 1 >= len(toks) or toks[i + 1].text != "(")):
            out.append(t)
            i += 1
            continue
        params, body = mac
        if params is None:
            out.extend(expand([Tok(b.kind, b.text, t.line, b.sp) for b in paste(body)], macros, hide | {t.text}))
            i += 1
            continue
        args, j = call_args(toks, i + 2)
        amap = dict(zip(params, args))
        if params and params[-1] == "...":
            rest = []
            for k, a in enumerate(args[len(params) - 1:]):
                if k:
                    rest.append(Tok("op", ",", t.line))
                rest.extend(a)
            amap["__VA_ARGS__"] = rest
        res, k = [], 0
        while k < len(body):
            b = body[k]
            if b.text == "#" and k + 1 < len(body) and body[k + 1].text in amap:
                s = "".join((" " if a.sp and n else "") + a.text for n, a in enumerate(amap[body[k + 1].text]))
                res.append(Tok("str", '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"', t.line, b.sp))
                k += 2
                continue
            near = (k + 1 < len(body) and body[k + 1].text == "##") or (k and body[k - 1].text == "##")
            if b.kind == "id" and b.text in amap:
                a = amap[b.text]
                res.extend(a if near else expand(a, macros, hide))
            else:
                res.append(Tok(b.kind, b.text, t.line, b.sp))
            k += 1
        out.extend(expand(paste(res), macros, hide | {t.text}))
        i = j + 1
    return out


def paste(toks):
    if not any(t.text == "##" for t in toks):
        return toks
    out, i = [], 0
    while i < len(toks):
        if toks[i].text == "##" and out and i + 1 < len(toks):
            a = out.pop()
            new = tokenize(a.text + toks[i + 1].text, a.line)
            if new:
                new[0].sp = a.sp
            out.extend(new)
            i += 2
        else:
            out.append(toks[i])
            i += 1
    return out


# Expressions are tuples: ("num", text) ("str", texts) ("chr", text) ("name", qualified)
# ("call", f, args) ("un", op, x) ("post", op, x) ("bin", op, a, b) ("assign", op, a, b) ("cond", c, a, b)
# ("cast", type, x) ("construct", type, args) ("member", x, op, name) ("index", x, i) ("init", items)
# ("sizeof", text) ("paren", x); in an init: ("field", name, x) ("at", index, x)
PREC = [["||"], ["&&"], ["|"], ["^"], ["&"], ["==", "!="], ["<", ">", "<=", ">="], ["<<", ">>"], ["+", "-"],
        ["*", "/", "%"]]
CASTS = {"const_cast", "static_cast", "reinterpret_cast"}
TYPES = {"int", "float", "double", "char", "short", "bool", "uint", "uchar", "ushort", "int64_t", "uint64_t",
         "int8_t", "uint8_t", "int16_t", "uint16_t", "int32_t", "uint32_t", "unsigned", "size_t", "long", "const",
         "signed", "void", "struct"}


class Parser:
    def __init__(self, toks):
        self.t, self.i = toks, 0

    def peek(self, k=0):
        return self.t[self.i + k].text if self.i + k < len(self.t) else ""

    def kind(self, k=0):
        return self.t[self.i + k].kind if self.i + k < len(self.t) else ""

    def next(self):
        self.i += 1
        return self.t[self.i - 1]

    def accept(self, s):
        if self.peek() == s and self.kind() in ("op", "id"):
            self.i += 1
            return True
        return False

    def fail(self, what):
        ctx = " ".join(x.text for x in self.t[max(0, self.i - 8):self.i + 8])
        line = self.t[min(self.i, len(self.t) - 1)].line if self.t else 0
        raise SyntaxError(f"{what} at {self.peek()!r} line {line}: {ctx}")

    def want(self, s):
        if not self.accept(s):
            self.fail(f"expected {s!r}")

    def expr(self):
        a = self.binary(0)
        if self.accept("?"):
            b = self.expr()
            self.want(":")
            return ("cond", a, b, self.expr())
        if self.peek() in ("=", "+=", "-=", "|=", "&=", "*=", "/=", "<<=", ">>="):
            op = self.next().text
            return ("assign", op, a, self.init())
        return a

    def binary(self, level):
        if level == len(PREC):
            return self.unary()
        a = self.binary(level + 1)
        while self.kind() == "op" and self.peek() in PREC[level]:
            op = self.next().text
            a = ("bin", op, a, self.binary(level + 1))
        return a

    def type_in_parens(self):
        """The length of a parenthesised type at the cursor (a C cast), or 0."""
        j, ok = 1, False
        while self.kind(j) == "id" or self.peek(j) in ("*", "::", "&"):
            ok |= self.peek(j) in TYPES or self.peek(j) == "*"
            j += 1
        if self.peek(j) != ")" or j == 1:
            return 0
        single = j == 2 and self.peek(1)[:1].isupper() and self.kind(j + 1) in ("id", "num", "str")
        return j if ok or single else 0

    def unary(self):
        t = self.peek()
        if self.kind() == "op" and t in ("-", "+", "!", "~", "*", "&", "++", "--"):
            self.next()
            return ("un", t, self.unary())
        if t == "(":
            j = self.type_in_parens()
            if j:
                ty = " ".join(self.peek(k) for k in range(1, j))
                self.i += j + 1
                return ("cast", ty, self.unary())
        if t == "sizeof":
            self.next()
            self.want("(")
            args, j = call_args(self.t, self.i)
            self.i = j + 1
            return ("sizeof", "".join(x.text for a in args for x in a))
        return self.postfix()

    def args(self, end=")"):
        out = []
        while not self.accept(end):
            if end == "}" and self.peek() == ".":  # .member = value
                self.next()
                name = self.next().text
                self.accept("=")
                out.append(("field", name, self.init()))
            elif end == "}" and self.peek() == "[":  # [index] = value
                self.next()
                idx = self.expr()
                self.want("]")
                self.want("=")
                out.append(("at", idx, self.init()))
            else:
                out.append(self.init())
            if not self.accept(","):
                self.want(end)
                break
        return out

    def init(self):
        return ("init", self.args("}")) if self.accept("{") else self.expr()

    def postfix(self):
        a = self.primary()
        while self.kind() == "op":
            t = self.peek()
            if t == "(":
                self.next()
                a = ("call", a, self.args())
            elif t == "[":
                self.next()
                a = ("index", a, self.expr())
                self.want("]")
            elif t in (".", "->"):
                self.next()
                a = ("member", a, t, self.next().text)
            elif t in ("++", "--"):
                self.next()
                a = ("post", t, a)
            elif t == "{" and a[0] == "name" and (re.match("e?[A-Z]", a[1].split("::")[-1]) or a[1] in TYPES):
                self.next()
                a = ("construct", a[1], self.args("}"))
            else:
                break
        return a

    def primary(self):
        k, t = self.kind(), self.peek()
        if k in ("num", "chr"):
            return (k, self.next().text)
        if k == "str":
            s = []
            while self.kind() == "str":
                s.append(self.next().text)
            return ("str", s)
        if t == "(":
            self.next()
            e = self.expr()
            self.want(")")
            return ("paren", e)
        if t == "{":
            return self.init()
        if k == "id" or t == "::":
            if t in CASTS:
                self.next()
                self.want("<")
                depth, ty = 1, []
                while depth:
                    x = self.next().text
                    depth += (x == "<") - (x == ">")
                    ty.append(x)
                self.want("(")
                e = self.expr()
                self.want(")")
                return ("cast", " ".join(ty[:-1]), e)
            name = self.next().text if k == "id" else ""
            while self.peek() == "::" and self.kind(1) == "id":
                self.next()
                name += ("::" if name else "") + self.next().text
            return ("name", name)
        self.fail("unexpected")


ESC = {"n": "\n", "t": "\t", "\\": "\\", '"': '"', "'": "'", "r": "\r", "a": "\a", "b": "\b", "f": "\f", "v": "\v",
       "?": "?"}


def c_string(parts):
    """The bytes of adjacent string literals, decoded as UTF-8."""
    out = bytearray()
    for p in parts:
        if p.startswith('R"('):
            out += p[3:-2].encode()
            continue
        s, i = p[p.index('"') + 1:-1], 0
        while i < len(s):
            c = s[i]
            if c != "\\":
                out += c.encode()
                i += 1
                continue
            e = s[i + 1]
            if e == "x":
                m = re.match(r"[0-9a-fA-F]+", s[i + 2:])
                out.append(int(m[0], 16) & 255)
                i += 2 + len(m[0])
            elif e == "u":
                out += chr(int(s[i + 2:i + 6], 16)).encode()
                i += 6
            elif e in "01234567":
                m = re.match(r"[0-7]{1,3}", s[i + 1:])
                out.append(int(m[0], 8) & 255)
                i += 1 + len(m[0])
            else:
                out += b"" if e == "\n" else ESC[e].encode()
                i += 2
    return out.decode("utf-8")


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


class F32(float):
    """A C float: arithmetic between floats rounds to single precision."""


class U32(int):
    """An unsigned int."""


class I64(int):
    """A 64-bit integer."""


def wrap(v, like):
    """An integer result in the type C gives it: 64-bit, unsigned or int."""
    if any(isinstance(x, I64) for x in like):
        v &= 2**64 - 1
        return I64(v - 2**64 if v >> 63 else v)
    if any(isinstance(x, U32) for x in like):
        return U32(v & (2**32 - 1))
    v &= 2**32 - 1
    return v - 2**32 if v >> 31 else v


class Unknown(Exception):
    pass


BUILTIN = {
    "INT_MAX": 2**31 - 1, "INT_MIN": -2**31, "FLT_MAX": F32(3.4028234663852886e38), "SHRT_MAX": 32767,
    "SHRT_MIN": -32768, "USHRT_MAX": 65535, "UCHAR_MAX": 255, "UINT_MAX": U32(2**32 - 1), "true": True, "false": False,
    "FLT_EPSILON": F32(1.1920928955078125e-07), "INT8_MAX": 127, "CHAR_MAX": 127, "INT64_MAX": I64(2**63 - 1),
    "nullptr": None, "NULL": None, "FLT_MIN": F32(1.1754943508222875e-38), "INT16_MAX": 32767, "INT32_MAX": 2**31 - 1,
    "INT8_MIN": -128, "UINT8_MAX": 255, "UINT16_MAX": 65535, "UINT32_MAX": U32(2**32 - 1), "CHAR_MIN": -128,
    "INFINITY": F32(math.inf),
}


class Constants:
    """Enumerators, macros and constexpr values of every header, evaluated when asked for."""

    def __init__(self, src):
        self.src, self.entries, self.macros, self.cache, self.member_size = src, {}, {}, {}, None

    @staticmethod
    def load(src, cache):
        if os.path.exists(cache):
            with open(cache, "rb") as f:
                return pickle.load(f)
        c = Constants(src)
        for d, _, files in os.walk(os.path.join(src, "source/blender")):
            for n in sorted(files):
                if n.endswith((".h", ".hh")):
                    c.read(os.path.join(d, n))
        # The icons are an enum made by including a list of macros.
        with open(os.path.join(src, "source/blender/editors/include/UI_icons.hh"), encoding="utf-8") as f:
            names = re.findall(r"^\s*DEF_ICON(\w*)\((\w+)\)", strip_comments(f.read()), re.M)
        for i, (kind, name) in enumerate(names):
            name = ("BLANK_" if kind == "_BLANK" else "") + name
            c.add("blender::ICON_" + name, "expr", ([Tok("num", str(i))], ["blender"], "UI_icons.hh"))
        with open(cache, "wb") as f:
            pickle.dump(c, f)
        return c

    def add(self, qualified, kind, data):
        self.entries.setdefault(qualified.split("::")[-1], []).append((qualified, kind, data))

    def read(self, path, defs=DEFINES):
        with open(path, encoding="utf-8", errors="replace") as f:
            text, defines = preprocess(f.read(), defs)
        rel = os.path.relpath(path, self.src).replace("\\", "/")
        for _, name, params, body in defines:
            self.macros.setdefault(name, []).append((params, body, rel))
        self.scan(tokenize("\n".join("" if x.startswith("#") else x for x in text.split("\n"))), rel)

    def scan(self, toks, rel):
        stack, i, n = [], 0, len(toks)
        while i < n:
            t = toks[i].text
            path = [s for s in stack if s]
            if t == "namespace":
                j, name = i + 1, []
                while j < n and toks[j].text not in ("{", ";", "="):
                    if toks[j].kind == "id":
                        name.append(toks[j].text)
                    j += 1
                if j < n and toks[j].text == "{":
                    stack.append("::".join(name))
                i = j + 1
                continue
            if t in ("struct", "class") and i + 1 < n and toks[i + 1].kind == "id":
                j = i + 1
                bases = i + 2 < n and toks[i + 2].text in (":", "final")
                while j < n and toks[j].text not in (("{", ";") if bases else "{;()=,>*&"):
                    j += 1
                if j < n and toks[j].text == "{":
                    stack.append(toks[i + 1].text)
                    i = j + 1
                    continue
            if t == "enum":
                j, name = i + 1, ""
                scoped = toks[j].text in ("class", "struct")
                j += scoped
                if toks[j].kind == "id":
                    name = toks[j].text
                    j += 1
                while j < n and toks[j].text not in ("{", ";", ")", ","):
                    j += 1
                i = self.enum(toks, j + 1, path, name, scoped, rel) if j < n and toks[j].text == "{" else j
                continue
            if t in ("constexpr", "const") and not (i and toks[i - 1].text in ("(", ",")):
                j, last = i + 1, None
                while j < n and (toks[j].kind == "id" or toks[j].text in ("::", "*")):
                    last = toks[j].text if toks[j].kind == "id" else last
                    j += 1
                if j < n and toks[j].text in ("=", "{") and last:
                    start = j + 1 if toks[j].text == "=" else j
                    k, depth = start, 0
                    while k < n and not (toks[k].text == ";" and depth == 0):
                        if toks[k].kind == "op":
                            depth += (toks[k].text in "({[") - (toks[k].text in ")}]")
                        k += 1
                    if k - j < 60:
                        self.add("::".join(path + [last]), "expr", (toks[start:k], path, rel))
                    i = k
                    continue
            if t == "{":
                stack.append("")
            elif t == "}" and stack:
                stack.pop()
            i += 1

    def enum(self, toks, i, path, name, scoped, rel):
        prev, n = None, len(toks)
        while i < n and toks[i].text != "}":
            if toks[i].kind != "id":
                i += 1
                continue
            e, expr = toks[i].text, None
            i += 1
            while i < n and toks[i].text not in ("=", ",", "}"):  # attributes before the value
                i += 1
            if i < n and toks[i].text == "=":
                j, depth = i + 1, 0
                while not (depth == 0 and toks[j].text in (",", "}")):
                    if toks[j].kind == "op":
                        depth += (toks[j].text in "({[") - (toks[j].text in ")}]")
                    j += 1
                expr, i = toks[i + 1:j], j
            q = "::".join(path + ([name] if scoped else []) + [e])
            data = (expr, prev, path + ([name] if name else []), rel)
            self.add(q, "enum", data)
            if not scoped and name:
                self.add("::".join(path + [name, e]), "enum", data)
            prev = q
            if i < n and toks[i].text == ",":
                i += 1
        return i + 1

    def find(self, name, scope=()):
        """The entry a name means, the one sharing most of the scope it is used in first."""
        cands = [c for c in self.entries.get(name.split("::")[-1], []) if c[0] == name or c[0].endswith("::" + name)]
        s = [x for p in scope for x in p.split("::")]

        def score(c):
            q = c[0].split("::")[:-name.count("::") - 1]
            return (-sum(1 for x in q if x in s), len(q))
        return min(cands, key=score) if cands else None

    def value(self, name, scope=(), local=None):
        """The value of a constant (int, F32, float, str, None); raises Unknown."""
        if local and name in local:
            v = local[name]
            return self.eval(v, scope, local) if isinstance(v, tuple) else v
        if name in BUILTIN:
            return BUILTIN[name]
        key = (name, tuple(scope))
        if key in self.cache:
            return self.cache[key]
        e = self.find(name, scope)
        if e and e[1] == "enum":
            expr, prev, path, _ = e[2]
            v = self.eval_toks(expr, path) if expr is not None else 0 if prev is None else self.value(prev, path) + 1
        elif e:
            v = self.eval_toks(e[2][0], e[2][1])
        elif name in self.macros and self.macros[name][0][0] is None and self.macros[name][0][1]:
            v = self.eval_toks(tokenize(self.macros[name][0][1]), scope)
        else:
            raise Unknown(name)
        self.cache[key] = v
        return v

    def function_macros(self, toks, mac=None):
        """The function-like macros of the headers that `toks` uses, for `expand`."""
        mac = {} if mac is None else mac
        for t in toks:
            if t.kind == "id" and t.text not in mac and t.text in self.macros:
                params, body, _ = self.macros[t.text][0]
                if params is not None:
                    mac[t.text] = (params, tokenize(body))
                    self.function_macros(mac[t.text][1], mac)
        return mac

    def eval_toks(self, toks, scope=(), local=None):
        mac = {k: v for k, v in self.function_macros(toks).items() if k not in ("DEG2RADF", "DEG2RAD", "N_")}
        return self.eval(Parser(expand(toks, mac)).init(), scope, local)

    def eval(self, e, scope=(), local=None):
        k = e[0]
        if k == "num":
            return num_value(e[1])
        if k == "chr":
            return ord(c_string(['"' + e[1][1:-1].replace('"', '\\"') + '"']))
        if k == "str":
            return c_string(e[1])
        if k == "paren":
            return self.eval(e[1], scope, local)
        if k == "name":
            return self.value(e[1], scope, local)
        if k == "cast" or (k == "construct" and len(e[2]) < 2):
            return cast(e[1], self.eval(e[2] if k == "cast" else e[2][0], scope, local) if e[2] else 0)
        if k == "un" and e[1] in "-+~!":
            v = self.eval(e[2], scope, local)
            r = -v if e[1] == "-" else v if e[1] == "+" else ~v if e[1] == "~" else not v
            return F32(r) if isinstance(v, F32) else r if isinstance(r, (float, bool)) else wrap(r, [v])
        if k == "bin":
            return arith(e[1], self.eval(e[2], scope, local), self.eval(e[3], scope, local))
        if k == "cond":
            return self.eval(e[2] if self.eval(e[1], scope, local) else e[3], scope, local)
        if k == "sizeof":
            return self.sizeof(e[1])
        if k == "call" and e[1][0] == "name":
            f = e[1][1].split("::")[-1]
            if f in ("N_", "IFACE_", "TIP_", "CTX_N_"):
                return self.eval(e[2][-1], scope, local)
            if len(e[2]) == 1:
                v = self.eval(e[2][0], scope, local)
                if f == "DEG2RADF":
                    return F32(f32(float(v) * f32(math.pi / 180.0)))
                if f == "DEG2RAD":
                    return float(v) * (math.pi / 180.0)
                if f in TYPES or f[:1].isupper() or f[:1] == "e" or f == "to_underlying":
                    return cast(f, v)
        raise Unknown(str(e)[:120])

    def sizeof(self, t):
        t = t.replace("(*PointCache::info)", "char")
        if t.startswith("*"):
            return 1  # one char of a string
        if t == "bke::FileHandlerType::idname":
            return self.value("OP_MAX_TYPENAME")
        if t == "ID::deep_hash.data":
            t = "IDHash::data"
        prim = {"char": 1, "short": 2, "int": 4, "float": 4, "double": 8, "void*": 8, "bool": 1}
        if t in prim:
            return prim[t]
        m = re.match(r"(\w+)::(\w+)$", t) or re.match(r"\(\((\w+)\*\)(?:0|nullptr|NULL)\)->(\w+)$", t)
        if m and self.member_size:
            return self.member_size(m[1], m[2])
        raise Unknown("sizeof " + t)


def num_value(t):
    s = t.replace("'", "")
    if re.match(r"0[xX]", s):
        v = int(re.sub(r"[uUlL]+$", "", s), 16)
        return I64(v) if v >> 32 else U32(v) if v >> 31 or s[-1] in "uU" else v
    if re.search(r"[.eE]", s) or s[-1:] in "fF":
        return F32(f32(float(s.rstrip("fF")))) if s[-1] in "fF" else float(s.rstrip("lL"))
    d = re.sub(r"[uUlL]+$", "", s)
    v = int(d, 8) if len(d) > 1 and d[0] == "0" else int(d)
    return I64(v) if "ll" in s.lower() or v >> 31 else U32(v) if s[-1] in "uU" else v


INTS = {"char": (8, True), "short": (16, True), "int": (32, True), "uint": (32, False), "unsigned int": (32, False),
        "uchar": (8, False), "ushort": (16, False), "uint8_t": (8, False), "uint16_t": (16, False),
        "uint32_t": (32, False), "int8_t": (8, True), "int16_t": (16, True), "int32_t": (32, True),
        "int64_t": (64, True), "uint64_t": (64, False)}


def cast(ty, v):
    ty = ty.replace("const ", "").strip()
    if ty == "float":
        return F32(f32(float(v)))
    if ty == "double":
        return float(v)
    if ty == "bool":
        return bool(v)
    if ty in INTS:
        bits, signed = INTS[ty]
        v = int(v) & ((1 << bits) - 1)
        v = v - (1 << bits) if signed and v >> (bits - 1) else v
        return I64(v) if bits == 64 else U32(v) if bits == 32 and not signed else v
    return v


def arith(op, a, b):
    if op in ("&&", "||"):
        return bool(a and b) if op == "&&" else bool(a or b)
    if op in ("==", "!=", "<", ">", "<=", ">="):
        return {"==": a == b, "!=": a != b, "<": a < b, ">": a > b, "<=": a <= b, ">=": a >= b}[op]
    single = (isinstance(a, F32) and isinstance(b, (F32, int))) or (isinstance(b, F32) and isinstance(a, int))
    if op == "/" and not isinstance(a, float) and not isinstance(b, float):
        r = abs(a) // abs(b)
        return wrap(r if (a < 0) == (b < 0) else -r, [a, b])
    r = {"|": lambda: a | b, "&": lambda: a & b, "^": lambda: a ^ b, "<<": lambda: a << b, ">>": lambda: a >> b,
         "+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "/": lambda: a / b, "%": lambda: a % b}[op]()
    if isinstance(r, float):
        return F32(f32(r)) if single else r
    return wrap(r, [a] if op in ("<<", ">>") else [a, b])
