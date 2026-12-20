# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""CPython's trees of Python files, to compare with the ones `crates/python` makes.

    python3 tools/dump_ast.py FOLDER > crates/python/tests/data/trees.txt

One line for each file: its name and the CRC of its tree, written as `ast::dump` writes it. With
`--file FILE` the tree itself.
"""

import ast
import os
import struct
import sys
import zlib

BOOL = {ast.And: "And", ast.Or: "Or"}


def text(t):
    return " " + ("-" if t is None else t)


def maybe(e):
    return "-" if e is None else expr(e)


def exprs(es):
    return "(" + "".join(expr(e) for e in es) + ")"


def constant(v):
    if isinstance(v, bool) or v is None:
        return text(str(v))
    if v is Ellipsis:
        return text("Ellipsis")
    if isinstance(v, int):
        return text(str(v))
    if isinstance(v, float):
        return text("f" + struct.pack(">d", v).hex())
    return text("b" + v.hex() if isinstance(v, bytes) else "s" + v.encode("utf-8").hex())


def keywords(ks):
    return "(" + "".join("(k%s%s)" % (text(k.arg), expr(k.value)) for k in ks) + ")"


def params(a):
    positional = a.posonlyargs + a.args
    defaults = [None] * (len(positional) - len(a.defaults)) + a.defaults
    out = "(args" + text(str(len(a.posonlyargs)))
    for names, values in ((positional, defaults), (a.kwonlyargs, a.kw_defaults)):
        out += "(" + "".join("(a%s%s)" % (text(n.arg), maybe(v)) for n, v in zip(names, values)) + ")"
    return out + text(a.vararg and a.vararg.arg) + text(a.kwarg and a.kwarg.arg) + ")"


def comp(kind, element, value, generators):
    out = "(%sComp%s%s" % (kind, expr(element), maybe(value))
    for g in generators:
        out += "(for%s%s%s)" % (expr(g.target), expr(g.iter), exprs(g.ifs))
    return out + ")"


def expr(e):
    n = type(e).__name__
    if n == "Name":
        return "(Name%s)" % text(e.id)
    if n == "Constant":
        return "(Constant%s)" % constant(e.value)
    if n == "Attribute":
        return "(Attribute%s%s)" % (expr(e.value), text(e.attr))
    if n == "Subscript":
        return "(Subscript%s%s)" % (expr(e.value), expr(e.slice))
    if n == "Slice":
        return "(Slice%s%s%s)" % (maybe(e.lower), maybe(e.upper), maybe(e.step))
    if n == "Call":
        return "(Call%s%s%s)" % (expr(e.func), exprs(e.args), keywords(e.keywords))
    if n in ("Tuple", "List", "Set"):
        return "(%s%s)" % (n, exprs(e.elts))
    if n == "Dict":
        return "(Dict%s)" % "".join(maybe(k) + expr(v) for k, v in zip(e.keys, e.values))
    if n == "UnaryOp":
        return "(%s%s)" % (type(e.op).__name__, expr(e.operand))
    if n == "BinOp":
        return "(%s%s%s)" % (type(e.op).__name__, expr(e.left), expr(e.right))
    if n == "BoolOp":
        return "(%s%s)" % (BOOL[type(e.op)], exprs(e.values))
    if n == "Compare":
        rest = "".join(text(type(o).__name__) + expr(c) for o, c in zip(e.ops, e.comparators))
        return "(Compare%s%s)" % (expr(e.left), rest)
    if n == "IfExp":
        return "(IfExp%s%s%s)" % (expr(e.test), expr(e.body), expr(e.orelse))
    if n == "Lambda":
        return "(Lambda%s%s)" % (params(e.args), expr(e.body))
    if n in ("ListComp", "SetComp"):
        return comp(n[:-4], e.elt, None, e.generators)
    if n == "GeneratorExp":
        return comp("Generator", e.elt, None, e.generators)
    if n == "DictComp":
        return comp("Dict", e.key, e.value, e.generators)
    if n == "Starred":
        return "(Starred%s)" % expr(e.value)
    if n == "NamedExpr":
        return "(NamedExpr%s%s)" % (text(e.target.id), expr(e.value))
    if n == "Yield":
        return "(Yield%s)" % maybe(e.value)
    if n == "YieldFrom":
        return "(YieldFrom%s)" % expr(e.value)
    raise SystemExit("expression " + n)


def pattern(p):
    n = type(p).__name__
    if n == "MatchValue":
        return "(MatchValue%s)" % expr(p.value)
    if n == "MatchSingleton":
        return "(MatchSingleton%s)" % constant(p.value)
    if n in ("MatchSequence", "MatchOr"):
        return "(%s%s)" % (n, "".join(pattern(q) for q in p.patterns))
    if n == "MatchStar":
        return "(MatchStar%s)" % text(p.name)
    if n == "MatchAs":
        return "(MatchAs%s%s)" % (pattern(p.pattern) if p.pattern else "", text(p.name))
    raise SystemExit("pattern " + n)


def aliases(names):
    return "".join("(as%s%s)" % (text(a.name), text(a.asname)) for a in names)


def stmts(body):
    return "(" + "".join(stmt(s) for s in body) + ")"


def stmt(s):
    n = type(s).__name__
    if n == "Expr":
        inner = expr(s.value)
    elif n == "Assign":
        inner = exprs(s.targets) + expr(s.value)
    elif n == "AugAssign":
        inner = expr(s.target) + text(type(s.op).__name__) + expr(s.value)
    elif n == "AnnAssign":
        inner = expr(s.target) + expr(s.annotation) + maybe(s.value)
    elif n == "Return":
        inner = maybe(s.value)
    elif n == "Delete":
        inner = exprs(s.targets)
    elif n in ("Pass", "Break", "Continue"):
        inner = ""
    elif n in ("If", "While"):
        inner = expr(s.test) + stmts(s.body) + stmts(s.orelse)
    elif n == "For":
        inner = expr(s.target) + expr(s.iter) + stmts(s.body) + stmts(s.orelse)
    elif n == "With":
        inner = "".join(expr(i.context_expr) + maybe(i.optional_vars) for i in s.items) + stmts(s.body)
    elif n == "Try":
        inner = stmts(s.body) + "".join("(except%s%s%s)" % (maybe(h.type), text(h.name), stmts(h.body)) for h in s.handlers)
        inner += stmts(s.orelse) + stmts(s.finalbody)
    elif n == "Raise":
        inner = maybe(s.exc) + maybe(s.cause)
    elif n == "Assert":
        inner = expr(s.test) + maybe(s.msg)
    elif n in ("Global", "Nonlocal"):
        inner = "".join(text(x) for x in s.names)
    elif n == "Import":
        inner = aliases(s.names)
    elif n == "ImportFrom":
        inner = text(s.module) + text(str(s.level)) + aliases(s.names)
    elif n == "FunctionDef":
        inner = text(s.name) + params(s.args) + stmts(s.body) + exprs(s.decorator_list)
    elif n == "ClassDef":
        inner = text(s.name) + exprs(s.bases) + keywords(s.keywords) + stmts(s.body) + exprs(s.decorator_list)
    elif n == "Match":
        inner = expr(s.subject)
        inner += "".join("(case%s%s%s)" % (pattern(c.pattern), maybe(c.guard), stmts(c.body)) for c in s.cases)
    else:
        raise SystemExit("statement " + n)
    return "(%s%s)" % (n, inner)


def tree(path):
    with open(path, encoding="utf-8") as f:
        return stmts(ast.parse(f.read()).body)


def main():
    if sys.argv[1] == "--file":
        print(tree(sys.argv[2]))
        return
    root = sys.argv[1]
    paths = sorted(os.path.relpath(os.path.join(d, f), root).replace(os.sep, "/")
                   for d, _, fs in os.walk(root) for f in fs if f.endswith(".py"))
    for p in paths:
        print(p, zlib.crc32(tree(os.path.join(root, p)).encode()))


main()
