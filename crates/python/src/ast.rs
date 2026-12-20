// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Python programs as trees, in the shape of CPython's `ast` module.

use std::fmt::Write;
use std::rc::Rc;

pub type Text = Rc<str>;

#[derive(Clone, PartialEq, Debug)]
pub enum Const {
    None,
    True,
    False,
    Ellipsis,
    Int(i64),
    Float(f64),
    Str(Text),
    Bytes(Rc<[u8]>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BinOp {
    Add,
    Sub,
    Mult,
    Div,
    FloorDiv,
    Mod,
    Pow,
    MatMult,
    BitAnd,
    BitOr,
    BitXor,
    LShift,
    RShift,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnaryOp {
    Not,
    USub,
    UAdd,
    Invert,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CmpOp {
    Eq,
    NotEq,
    Lt,
    LtE,
    Gt,
    GtE,
    Is,
    IsNot,
    In,
    NotIn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompKind {
    List,
    Set,
    Dict,
    Generator,
}

/// `for target in iter if ...` inside a comprehension.
#[derive(Clone, PartialEq, Debug)]
pub struct Comprehension {
    pub target: Expr,
    pub iter: Expr,
    pub ifs: Vec<Expr>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Param {
    pub name: Text,
    pub default: Option<Expr>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Params {
    pub positional: Vec<Param>,
    /// How many of those can't be given by name.
    pub positional_only: usize,
    pub args: Option<Text>,
    pub keyword_only: Vec<Param>,
    pub kwargs: Option<Text>,
}

/// An expression with its line.
#[derive(Clone, PartialEq, Debug)]
pub struct Expr {
    pub line: u32,
    pub kind: ExprKind,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ExprKind {
    Name(Text),
    Constant(Const),
    Attribute(Box<Expr>, Text),
    Subscript(Box<Expr>, Box<Expr>),
    Slice(Option<Box<Expr>>, Option<Box<Expr>>, Option<Box<Expr>>),
    /// A keyword without a name is `**`.
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
        keywords: Vec<(Option<Text>, Expr)>,
    },
    Tuple(Vec<Expr>),
    List(Vec<Expr>),
    Set(Vec<Expr>),
    /// An entry without a key is `**`.
    Dict(Vec<(Option<Expr>, Expr)>),
    Unary(UnaryOp, Box<Expr>),
    Binary(Box<Expr>, BinOp, Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Compare(Box<Expr>, Vec<(CmpOp, Expr)>),
    /// Test, then, else.
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Lambda(Rc<Params>, Rc<Expr>),
    Comp {
        kind: CompKind,
        element: Box<Expr>,
        value: Option<Box<Expr>>,
        generators: Vec<Comprehension>,
    },
    Starred(Box<Expr>),
    Named(Text, Box<Expr>),
    Yield(Option<Box<Expr>>),
    YieldFrom(Box<Expr>),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Function {
    pub name: Text,
    pub params: Params,
    pub body: Vec<Stmt>,
    pub decorators: Vec<Expr>,
    /// Has a `yield` of its own.
    pub is_generator: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Class {
    pub name: Text,
    pub bases: Vec<Expr>,
    pub keywords: Vec<(Option<Text>, Expr)>,
    pub body: Vec<Stmt>,
    pub decorators: Vec<Expr>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Handler {
    pub kind: Option<Expr>,
    pub name: Option<Text>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Pattern {
    Value(Expr),
    /// `None`, `True` or `False`.
    Singleton(Const),
    Sequence(Vec<Pattern>),
    Star(Option<Text>),
    /// `pattern as name`; without both it is `_`.
    As(Option<Box<Pattern>>, Option<Text>),
    Or(Vec<Pattern>),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Case {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Stmt {
    pub line: u32,
    pub kind: StmtKind,
}

#[derive(Clone, PartialEq, Debug)]
pub enum StmtKind {
    Expr(Expr),
    Assign(Vec<Expr>, Expr),
    AugAssign(Expr, BinOp, Expr),
    /// The annotation and the value.
    AnnAssign(Expr, Expr, Option<Expr>),
    Return(Option<Expr>),
    Delete(Vec<Expr>),
    Pass,
    Break,
    Continue,
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    For(Expr, Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>, Vec<Stmt>),
    With(Vec<(Expr, Option<Expr>)>, Vec<Stmt>),
    Try {
        body: Vec<Stmt>,
        handlers: Vec<Handler>,
        orelse: Vec<Stmt>,
        finalbody: Vec<Stmt>,
    },
    Raise(Option<Expr>, Option<Expr>),
    Assert(Expr, Option<Expr>),
    Global(Vec<Text>),
    Nonlocal(Vec<Text>),
    Import(Vec<(Text, Option<Text>)>),
    /// The module, the names, and how many packages up.
    ImportFrom(Option<Text>, Vec<(Text, Option<Text>)>, u32),
    Function(Rc<Function>),
    Class(Rc<Class>),
    Match(Expr, Vec<Case>),
}

/// Writes a program as one line of brackets, the same as `tools/dump_ast.py` does with CPython's
/// tree of it: to compare the two.
#[must_use]
pub fn dump(body: &[Stmt]) -> String {
    let mut d = Dump(String::new());
    d.stmts(body);
    d.0
}

struct Dump(String);

impl Dump {
    fn open(&mut self, name: &str) {
        self.0.push('(');
        self.0.push_str(name);
    }

    fn node(&mut self, name: &str, inner: impl FnOnce(&mut Self)) {
        self.open(name);
        inner(self);
        self.0.push(')');
    }

    fn text(&mut self, text: Option<&str>) {
        self.0.push(' ');
        self.0.push_str(text.unwrap_or("-"));
    }

    fn stmts(&mut self, body: &[Stmt]) {
        self.node("", |d| body.iter().for_each(|s| d.stmt(s)));
    }

    fn exprs(&mut self, list: &[Expr]) {
        self.node("", |d| list.iter().for_each(|e| d.expr(e)));
    }

    fn maybe(&mut self, e: Option<&Expr>) {
        match e {
            Some(e) => self.expr(e),
            None => self.0.push('-'),
        }
    }

    fn keywords(&mut self, list: &[(Option<Text>, Expr)]) {
        self.node("", |d| {
            for (name, value) in list {
                d.node("k", |d| {
                    d.text(name.as_deref());
                    d.expr(value);
                });
            }
        });
    }

    fn constant(&mut self, c: &Const) {
        let text = match c {
            Const::None => "None".to_owned(),
            Const::True => "True".to_owned(),
            Const::False => "False".to_owned(),
            Const::Ellipsis => "Ellipsis".to_owned(),
            Const::Int(v) => v.to_string(),
            Const::Float(v) => format!("f{:016x}", v.to_bits()),
            Const::Str(s) => s.bytes().fold("s".to_owned(), |mut out, b| {
                let _ = write!(out, "{b:02x}");
                out
            }),
            Const::Bytes(s) => s.iter().fold("b".to_owned(), |mut out, b| {
                let _ = write!(out, "{b:02x}");
                out
            }),
        };
        self.text(Some(&text));
    }

    fn params(&mut self, p: &Params) {
        self.node("args", |d| {
            d.text(Some(&p.positional_only.to_string()));
            for list in [&p.positional, &p.keyword_only] {
                d.node("", |d| {
                    for a in list {
                        d.node("a", |d| {
                            d.text(Some(&a.name));
                            d.maybe(a.default.as_ref());
                        });
                    }
                });
            }
            d.text(p.args.as_deref());
            d.text(p.kwargs.as_deref());
        });
    }

    fn expr(&mut self, e: &Expr) {
        use ExprKind as E;
        match &e.kind {
            E::Name(n) => self.node("Name", |d| d.text(Some(n))),
            E::Constant(c) => self.node("Constant", |d| d.constant(c)),
            E::Attribute(v, n) => self.node("Attribute", |d| {
                d.expr(v);
                d.text(Some(n));
            }),
            E::Subscript(v, i) => self.node("Subscript", |d| {
                d.expr(v);
                d.expr(i);
            }),
            E::Slice(a, b, c) => self.node("Slice", |d| [a, b, c].into_iter().for_each(|e| d.maybe(e.as_deref()))),
            E::Call { func, args, keywords } => self.node("Call", |d| {
                d.expr(func);
                d.exprs(args);
                d.keywords(keywords);
            }),
            E::Tuple(l) => self.node("Tuple", |d| d.exprs(l)),
            E::List(l) => self.node("List", |d| d.exprs(l)),
            E::Set(l) => self.node("Set", |d| d.exprs(l)),
            E::Dict(l) => self.node("Dict", |d| {
                for (k, v) in l {
                    d.maybe(k.as_ref());
                    d.expr(v);
                }
            }),
            E::Unary(op, v) => self.node(&format!("{op:?}"), |d| d.expr(v)),
            E::Binary(a, op, b) => self.node(&format!("{op:?}"), |d| {
                d.expr(a);
                d.expr(b);
            }),
            E::And(l) => self.node("And", |d| d.exprs(l)),
            E::Or(l) => self.node("Or", |d| d.exprs(l)),
            E::Compare(a, rest) => self.node("Compare", |d| {
                d.expr(a);
                for (op, b) in rest {
                    d.text(Some(&format!("{op:?}")));
                    d.expr(b);
                }
            }),
            E::If(test, then, other) => self.node("IfExp", |d| [test, then, other].into_iter().for_each(|e| d.expr(e))),
            E::Lambda(p, body) => self.node("Lambda", |d| {
                d.params(p);
                d.expr(body);
            }),
            E::Comp { kind, element, value, generators } => self.node(&format!("{kind:?}Comp"), |d| {
                d.expr(element);
                d.maybe(value.as_deref());
                for g in generators {
                    d.node("for", |d| {
                        d.expr(&g.target);
                        d.expr(&g.iter);
                        d.exprs(&g.ifs);
                    });
                }
            }),
            E::Starred(v) => self.node("Starred", |d| d.expr(v)),
            E::Named(n, v) => self.node("NamedExpr", |d| {
                d.text(Some(n));
                d.expr(v);
            }),
            E::Yield(v) => self.node("Yield", |d| d.maybe(v.as_deref())),
            E::YieldFrom(v) => self.node("YieldFrom", |d| d.expr(v)),
        }
    }

    fn aliases(&mut self, names: &[(Text, Option<Text>)]) {
        for (name, other) in names {
            self.node("as", |d| {
                d.text(Some(name));
                d.text(other.as_deref());
            });
        }
    }

    fn pattern(&mut self, p: &Pattern) {
        match p {
            Pattern::Value(v) => self.node("MatchValue", |d| d.expr(v)),
            Pattern::Singleton(c) => self.node("MatchSingleton", |d| d.constant(c)),
            Pattern::Sequence(l) => self.node("MatchSequence", |d| l.iter().for_each(|p| d.pattern(p))),
            Pattern::Star(n) => self.node("MatchStar", |d| d.text(n.as_deref())),
            Pattern::As(p, n) => self.node("MatchAs", |d| {
                if let Some(p) = p {
                    d.pattern(p);
                }
                d.text(n.as_deref());
            }),
            Pattern::Or(l) => self.node("MatchOr", |d| l.iter().for_each(|p| d.pattern(p))),
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        use StmtKind as S;
        match &s.kind {
            S::Expr(e) => self.node("Expr", |d| d.expr(e)),
            S::Assign(targets, v) => self.node("Assign", |d| {
                d.exprs(targets);
                d.expr(v);
            }),
            S::AugAssign(t, op, v) => self.node("AugAssign", |d| {
                d.expr(t);
                d.text(Some(&format!("{op:?}")));
                d.expr(v);
            }),
            S::AnnAssign(t, a, v) => self.node("AnnAssign", |d| {
                d.expr(t);
                d.expr(a);
                d.maybe(v.as_ref());
            }),
            S::Return(v) => self.node("Return", |d| d.maybe(v.as_ref())),
            S::Delete(l) => self.node("Delete", |d| d.exprs(l)),
            S::Pass => self.open("Pass)"),
            S::Break => self.open("Break)"),
            S::Continue => self.open("Continue)"),
            S::If(t, a, b) => self.node("If", |d| {
                d.expr(t);
                d.stmts(a);
                d.stmts(b);
            }),
            S::For(t, i, a, b) => self.node("For", |d| {
                d.expr(t);
                d.expr(i);
                d.stmts(a);
                d.stmts(b);
            }),
            S::While(t, a, b) => self.node("While", |d| {
                d.expr(t);
                d.stmts(a);
                d.stmts(b);
            }),
            S::With(items, body) => self.node("With", |d| {
                for (e, n) in items {
                    d.expr(e);
                    d.maybe(n.as_ref());
                }
                d.stmts(body);
            }),
            S::Try { body, handlers, orelse, finalbody } => self.node("Try", |d| {
                d.stmts(body);
                for h in handlers {
                    d.node("except", |d| {
                        d.maybe(h.kind.as_ref());
                        d.text(h.name.as_deref());
                        d.stmts(&h.body);
                    });
                }
                d.stmts(orelse);
                d.stmts(finalbody);
            }),
            S::Raise(a, b) => self.node("Raise", |d| {
                d.maybe(a.as_ref());
                d.maybe(b.as_ref());
            }),
            S::Assert(a, b) => self.node("Assert", |d| {
                d.expr(a);
                d.maybe(b.as_ref());
            }),
            S::Global(l) => self.node("Global", |d| l.iter().for_each(|n| d.text(Some(n)))),
            S::Nonlocal(l) => self.node("Nonlocal", |d| l.iter().for_each(|n| d.text(Some(n)))),
            S::Import(l) => self.node("Import", |d| d.aliases(l)),
            S::ImportFrom(m, l, level) => self.node("ImportFrom", |d| {
                d.text(m.as_deref());
                d.text(Some(&level.to_string()));
                d.aliases(l);
            }),
            S::Function(f) => self.node("FunctionDef", |d| {
                d.text(Some(&f.name));
                d.params(&f.params);
                d.stmts(&f.body);
                d.exprs(&f.decorators);
            }),
            S::Class(c) => self.node("ClassDef", |d| {
                d.text(Some(&c.name));
                d.exprs(&c.bases);
                d.keywords(&c.keywords);
                d.stmts(&c.body);
                d.exprs(&c.decorators);
            }),
            S::Match(v, cases) => self.node("Match", |d| {
                d.expr(v);
                for c in cases {
                    d.node("case", |d| {
                        d.pattern(&c.pattern);
                        d.maybe(c.guard.as_ref());
                        d.stmts(&c.body);
                    });
                }
            }),
        }
    }
}
