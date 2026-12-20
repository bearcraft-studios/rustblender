// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tokens to trees: Python's grammar without `async`, f-strings, types of their own and the
//! patterns of `match` for classes and mappings. Parameters' and results' annotations are read
//! and dropped.

use crate::ast::{
    BinOp, Case, Class, CmpOp, CompKind, Comprehension, Const, Expr, ExprKind, Function, Handler, Param, Params,
    Pattern, Stmt, StmtKind, Text, UnaryOp,
};
use crate::lexer::{SyntaxError, Token, tokenize};
use std::rc::Rc;

type Res<T> = Result<T, SyntaxError>;

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "break", "class", "continue", "def", "del", "elif", "else",
    "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or",
    "pass", "raise", "return", "try", "while", "with", "yield",
];

const END: Token = Token::End;

struct Parser {
    tokens: Vec<(Token, u32)>,
    at: usize,
    /// For each function around here, whether it has a `yield`.
    yields: Vec<bool>,
    depth: u32,
}

/// Reads a program.
pub fn parse(source: &str) -> Res<Vec<Stmt>> {
    let mut p = Parser { tokens: tokenize(source)?, at: 0, yields: Vec::new(), depth: 0 };
    let mut body = Vec::new();
    while *p.peek() != Token::End {
        p.statement(&mut body)?;
    }
    Ok(body)
}

impl Parser {
    fn peek_at(&self, ahead: usize) -> &Token {
        self.tokens.get(self.at + ahead).map_or(&END, |t| &t.0)
    }

    fn peek(&self) -> &Token {
        self.peek_at(0)
    }

    fn line(&self) -> u32 {
        self.tokens.get(self.at).or(self.tokens.last()).map_or(0, |t| t.1)
    }

    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        self.at += 1;
        t
    }

    fn error<T>(&self, message: &str) -> Res<T> {
        Err(SyntaxError { line: self.line(), message: format!("{message}, not {:?}", self.peek()) })
    }

    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), Token::Op(o) if *o == op)
    }

    fn is_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Name(n) if &**n == word)
    }

    fn take_op(&mut self, op: &str) -> bool {
        let is = self.is_op(op);
        self.at += usize::from(is);
        is
    }

    fn take_word(&mut self, word: &str) -> bool {
        let is = self.is_word(word);
        self.at += usize::from(is);
        is
    }

    fn expect_op(&mut self, op: &str) -> Res<()> {
        if self.take_op(op) { Ok(()) } else { self.error(&format!("expected '{op}'")) }
    }

    fn expect_word(&mut self, word: &str) -> Res<()> {
        if self.take_word(word) { Ok(()) } else { self.error(&format!("expected '{word}'")) }
    }

    fn name(&mut self) -> Res<Text> {
        match self.peek() {
            Token::Name(n) if !KEYWORDS.contains(&&**n) => {
                let n = n.clone();
                self.at += 1;
                Ok(n)
            }
            _ => self.error("expected a name"),
        }
    }

    // Statements.

    fn block(&mut self) -> Res<Vec<Stmt>> {
        self.expect_op(":")?;
        let mut body = Vec::new();
        if *self.peek() != Token::Newline {
            self.simple_line(&mut body)?;
            return Ok(body);
        }
        self.at += 1;
        if self.next() != Token::Indent {
            self.at -= 1;
            return self.error("expected an indented block");
        }
        self.depth += 1;
        if self.depth > 80 {
            return self.error("too many blocks inside each other");
        }
        while !matches!(self.peek(), Token::Dedent | Token::End) {
            self.statement(&mut body)?;
        }
        self.depth -= 1;
        self.at += 1;
        Ok(body)
    }

    fn statement(&mut self, body: &mut Vec<Stmt>) -> Res<()> {
        let line = self.line();
        let word = match self.peek() {
            Token::Name(n) => n.clone(),
            Token::Op("@") => "@".into(),
            _ => "".into(),
        };
        let kind = match &*word {
            "if" => {
                self.at += 1;
                self.if_rest()?
            }
            "for" => {
                self.at += 1;
                let target = self.targets()?;
                self.expect_word("in")?;
                let iter = self.expressions()?;
                StmtKind::For(target, iter, self.block()?, self.else_block()?)
            }
            "while" => {
                self.at += 1;
                let test = self.named()?;
                StmtKind::While(test, self.block()?, self.else_block()?)
            }
            "with" => self.with()?,
            "try" => self.try_statement()?,
            "def" | "class" | "@" => self.definition()?,
            "match" if self.is_match() => self.match_statement()?,
            _ => return self.simple_line(body),
        };
        body.push(Stmt { line, kind });
        Ok(())
    }

    fn else_block(&mut self) -> Res<Vec<Stmt>> {
        if self.take_word("else") { self.block() } else { Ok(Vec::new()) }
    }

    fn if_rest(&mut self) -> Res<StmtKind> {
        let test = self.named()?;
        let then = self.block()?;
        let line = self.line();
        let other =
            if self.take_word("elif") { vec![Stmt { line, kind: self.if_rest()? }] } else { self.else_block()? };
        Ok(StmtKind::If(test, then, other))
    }

    fn with(&mut self) -> Res<StmtKind> {
        self.at += 1;
        // Brackets may be around all items, or belong to the first one.
        let start = self.at;
        if self.take_op("(")
            && let Ok(items) = self.with_items(true)
            && self.is_op(":")
        {
            return Ok(StmtKind::With(items, self.block()?));
        }
        self.at = start;
        let items = self.with_items(false)?;
        Ok(StmtKind::With(items, self.block()?))
    }

    fn with_items(&mut self, brackets: bool) -> Res<Vec<(Expr, Option<Expr>)>> {
        let mut items = Vec::new();
        loop {
            let e = self.expression()?;
            let name = if self.take_word("as") { Some(self.target()?) } else { None };
            items.push((e, name));
            if !self.take_op(",") || (brackets && self.is_op(")")) {
                break;
            }
        }
        if brackets {
            self.expect_op(")")?;
        }
        Ok(items)
    }

    fn try_statement(&mut self) -> Res<StmtKind> {
        self.at += 1;
        let body = self.block()?;
        let mut handlers = Vec::new();
        while self.take_word("except") {
            let kind = if self.is_op(":") { None } else { Some(self.expression()?) };
            let name = if self.take_word("as") { Some(self.name()?) } else { None };
            handlers.push(Handler { kind, name, body: self.block()? });
        }
        let orelse = self.else_block()?;
        let finalbody = if self.take_word("finally") { self.block()? } else { Vec::new() };
        if handlers.is_empty() && finalbody.is_empty() {
            return self.error("expected 'except' or 'finally'");
        }
        Ok(StmtKind::Try { body, handlers, orelse, finalbody })
    }

    fn definition(&mut self) -> Res<StmtKind> {
        let mut decorators = Vec::new();
        while self.take_op("@") {
            decorators.push(self.named()?);
            if self.next() != Token::Newline {
                self.at -= 1;
                return self.error("expected a line end");
            }
        }
        if self.take_word("class") {
            let name = self.name()?;
            let (bases, keywords) = if self.take_op("(") { self.arguments()? } else { Default::default() };
            let body = self.block()?;
            return Ok(StmtKind::Class(Rc::new(Class { name, bases, keywords, body, decorators })));
        }
        self.expect_word("def")?;
        let name = self.name()?;
        self.expect_op("(")?;
        let params = self.params(")", true)?;
        self.expect_op(")")?;
        if self.take_op("->") {
            self.expression()?;
        }
        self.yields.push(false);
        let body = self.block()?;
        let is_generator = self.yields.pop().unwrap_or(false);
        Ok(StmtKind::Function(Rc::new(Function { name, params, body, decorators, is_generator })))
    }

    fn params(&mut self, end: &str, annotated: bool) -> Res<Params> {
        let mut p = Params::default();
        let mut keyword_only = false;
        while !self.is_op(end) {
            if self.take_op("/") {
                p.positional_only = p.positional.len();
            } else if self.take_op("**") {
                p.kwargs = Some(self.param_name(annotated)?);
            } else if self.take_op("*") {
                keyword_only = true;
                if !self.is_op(",") {
                    p.args = Some(self.param_name(annotated)?);
                }
            } else {
                let name = self.param_name(annotated)?;
                let default = if self.take_op("=") { Some(self.expression()?) } else { None };
                let list = if keyword_only { &mut p.keyword_only } else { &mut p.positional };
                list.push(Param { name, default });
            }
            if !self.take_op(",") {
                break;
            }
        }
        Ok(p)
    }

    fn param_name(&mut self, annotated: bool) -> Res<Text> {
        let name = self.name()?;
        if annotated && self.take_op(":") {
            self.expression()?;
        }
        Ok(name)
    }

    /// `match` is only a word of the language at the start of such a statement.
    fn is_match(&self) -> bool {
        let starts = match self.peek_at(1) {
            Token::Op(o) => matches!(*o, "(" | "[" | "{" | "-" | "*"),
            Token::Newline => false,
            Token::Name(n) => !matches!(&**n, "in" | "is" | "and" | "or" | "if" | "for" | "as"),
            _ => true,
        };
        if !starts {
            return false;
        }
        // The line must end with a colon.
        let line = self.tokens.iter().skip(self.at).take_while(|t| t.0 != Token::Newline);
        line.last().is_some_and(|t| t.0 == Token::Op(":"))
    }

    fn match_statement(&mut self) -> Res<StmtKind> {
        self.at += 1;
        let subject = self.expressions()?;
        self.expect_op(":")?;
        if self.next() != Token::Newline || self.next() != Token::Indent {
            self.at -= 1;
            return self.error("expected an indented block");
        }
        let mut cases = Vec::new();
        while self.take_word("case") {
            let mut pattern = self.pattern()?;
            if self.is_op(",") {
                let mut list = vec![pattern];
                while self.take_op(",") && !self.is_op(":") && !self.is_word("if") {
                    list.push(self.pattern()?);
                }
                pattern = Pattern::Sequence(list);
            }
            let guard = if self.take_word("if") { Some(self.named()?) } else { None };
            cases.push(Case { pattern, guard, body: self.block()? });
        }
        if self.next() != Token::Dedent {
            self.at -= 1;
            return self.error("expected 'case'");
        }
        Ok(StmtKind::Match(subject, cases))
    }

    fn pattern(&mut self) -> Res<Pattern> {
        let mut list = vec![self.closed_pattern()?];
        while self.take_op("|") {
            list.push(self.closed_pattern()?);
        }
        let mut pattern = if list.len() == 1 { list.remove(0) } else { Pattern::Or(list) };
        if self.take_word("as") {
            pattern = Pattern::As(Some(Box::new(pattern)), Some(self.name()?));
        }
        Ok(pattern)
    }

    fn closed_pattern(&mut self) -> Res<Pattern> {
        if self.take_op("*") {
            let name = self.name()?;
            return Ok(Pattern::Star((&*name != "_").then_some(name)));
        }
        for (open, close) in [("(", ")"), ("[", "]")] {
            if self.take_op(open) {
                let mut list = Vec::new();
                let mut comma = open == "[";
                while !self.is_op(close) {
                    list.push(self.pattern()?);
                    if !self.take_op(",") {
                        break;
                    }
                    comma = true;
                }
                self.expect_op(close)?;
                return Ok(if list.len() == 1 && !comma { list.remove(0) } else { Pattern::Sequence(list) });
            }
        }
        let name = match self.peek() {
            Token::Name(n) if !KEYWORDS.contains(&&**n) && !matches!(self.peek_at(1), Token::Op("." | "(")) => {
                Some(n.clone())
            }
            _ => None,
        };
        if let Some(n) = name {
            self.at += 1;
            return Ok(Pattern::As(None, (&*n != "_").then_some(n)));
        }
        let value = self.unary()?;
        if let ExprKind::Constant(c @ (Const::None | Const::True | Const::False)) = value.kind {
            return Ok(Pattern::Singleton(c));
        }
        Ok(Pattern::Value(value))
    }

    /// Small statements up to the line's end.
    fn simple_line(&mut self, body: &mut Vec<Stmt>) -> Res<()> {
        loop {
            let line = self.line();
            let kind = self.simple()?;
            body.push(Stmt { line, kind });
            if !self.take_op(";") || *self.peek() == Token::Newline {
                break;
            }
        }
        match self.peek() {
            Token::Newline => self.at += 1,
            Token::End => {}
            _ => return self.error("expected a line end"),
        }
        Ok(())
    }

    fn at_end(&self) -> bool {
        matches!(self.peek(), Token::Newline | Token::End | Token::Op(";"))
    }

    fn simple(&mut self) -> Res<StmtKind> {
        let word = if let Token::Name(n) = self.peek() { n.clone() } else { "".into() };
        let keyword =
            KEYWORDS.contains(&&*word) && !matches!(&*word, "not" | "lambda" | "yield" | "None" | "True" | "False");
        self.at += usize::from(keyword);
        Ok(match &*word {
            "pass" => StmtKind::Pass,
            "break" => StmtKind::Break,
            "continue" => StmtKind::Continue,
            "return" => StmtKind::Return(if self.at_end() { None } else { Some(self.expressions()?) }),
            "del" => {
                let t = self.targets()?;
                StmtKind::Delete(if let ExprKind::Tuple(l) = t.kind { l } else { vec![t] })
            }
            "raise" => {
                let what = if self.at_end() { None } else { Some(self.expression()?) };
                let from = if self.take_word("from") { Some(self.expression()?) } else { None };
                StmtKind::Raise(what, from)
            }
            "assert" => {
                let test = self.expression()?;
                StmtKind::Assert(test, if self.take_op(",") { Some(self.expression()?) } else { None })
            }
            "global" | "nonlocal" => {
                let mut names = vec![self.name()?];
                while self.take_op(",") {
                    names.push(self.name()?);
                }
                if &*word == "global" { StmtKind::Global(names) } else { StmtKind::Nonlocal(names) }
            }
            "import" => {
                let mut names = vec![self.import_name()?];
                while self.take_op(",") {
                    names.push(self.import_name()?);
                }
                StmtKind::Import(names)
            }
            "from" => self.import_from()?,
            _ => {
                self.at -= usize::from(keyword);
                self.assignment()?
            }
        })
    }

    fn dotted(&mut self) -> Res<Text> {
        let mut name = self.name()?.to_string();
        while self.take_op(".") {
            name.push('.');
            name.push_str(&self.name()?);
        }
        Ok(name.into())
    }

    fn import_name(&mut self) -> Res<(Text, Option<Text>)> {
        let name = self.dotted()?;
        Ok((name, if self.take_word("as") { Some(self.name()?) } else { None }))
    }

    fn import_from(&mut self) -> Res<StmtKind> {
        let mut level = 0;
        loop {
            if self.take_op(".") {
                level += 1;
            } else if self.take_op("...") {
                level += 3;
            } else {
                break;
            }
        }
        let module = if self.is_word("import") { None } else { Some(self.dotted()?) };
        self.expect_word("import")?;
        if self.take_op("*") {
            return Ok(StmtKind::ImportFrom(module, vec![("*".into(), None)], level));
        }
        let brackets = self.take_op("(");
        let mut names = Vec::new();
        while !(brackets && self.is_op(")")) {
            let name = self.name()?;
            names.push((name, if self.take_word("as") { Some(self.name()?) } else { None }));
            if !self.take_op(",") {
                break;
            }
        }
        if brackets {
            self.expect_op(")")?;
        }
        Ok(StmtKind::ImportFrom(module, names, level))
    }

    fn assignment(&mut self) -> Res<StmtKind> {
        let first = self.expressions()?;
        const AUGMENTED: &[(&str, BinOp)] = &[
            ("+=", BinOp::Add),
            ("-=", BinOp::Sub),
            ("*=", BinOp::Mult),
            ("/=", BinOp::Div),
            ("//=", BinOp::FloorDiv),
            ("%=", BinOp::Mod),
            ("**=", BinOp::Pow),
            ("@=", BinOp::MatMult),
            ("&=", BinOp::BitAnd),
            ("|=", BinOp::BitOr),
            ("^=", BinOp::BitXor),
            ("<<=", BinOp::LShift),
            (">>=", BinOp::RShift),
        ];
        if let Some((_, op)) = AUGMENTED.iter().find(|a| self.is_op(a.0)) {
            self.at += 1;
            return Ok(StmtKind::AugAssign(first, *op, self.expressions()?));
        }
        if self.take_op(":") {
            let annotation = self.expression()?;
            let value = if self.take_op("=") { Some(self.expressions()?) } else { None };
            return Ok(StmtKind::AnnAssign(first, annotation, value));
        }
        let mut targets = vec![first];
        while self.take_op("=") {
            targets.push(self.expressions()?);
        }
        let Some(value) = targets.pop() else { return self.error("expected an expression") };
        Ok(if targets.is_empty() { StmtKind::Expr(value) } else { StmtKind::Assign(targets, value) })
    }

    // Expressions.

    /// One thing to assign to: what can't hold an `in`.
    fn target(&mut self) -> Res<Expr> {
        let line = self.line();
        if self.take_op("*") {
            let e = self.binary(0)?;
            return Ok(Expr { line, kind: ExprKind::Starred(Box::new(e)) });
        }
        self.binary(0)
    }

    fn targets(&mut self) -> Res<Expr> {
        let line = self.line();
        let first = self.target()?;
        if !self.is_op(",") {
            return Ok(first);
        }
        let mut list = vec![first];
        while self.take_op(",") && !self.is_word("in") && !self.at_end() {
            list.push(self.target()?);
        }
        Ok(Expr { line, kind: ExprKind::Tuple(list) })
    }

    /// One or several with commas between them, which make a tuple.
    fn expressions(&mut self) -> Res<Expr> {
        let line = self.line();
        let first = self.starred()?;
        if !self.is_op(",") {
            return Ok(first);
        }
        let mut list = vec![first];
        while self.take_op(",") {
            if self.at_end() || matches!(self.peek(), Token::Op("=" | ")" | "]" | "}" | ":")) {
                break;
            }
            list.push(self.starred()?);
        }
        Ok(Expr { line, kind: ExprKind::Tuple(list) })
    }

    fn starred(&mut self) -> Res<Expr> {
        let line = self.line();
        if self.take_op("*") {
            let e = self.binary(0)?;
            return Ok(Expr { line, kind: ExprKind::Starred(Box::new(e)) });
        }
        self.named()
    }

    fn named(&mut self) -> Res<Expr> {
        let line = self.line();
        if let (Token::Name(n), Token::Op(":=")) = (self.peek(), self.peek_at(1)) {
            let n = n.clone();
            self.at += 2;
            let value = self.expression()?;
            return Ok(Expr { line, kind: ExprKind::Named(n, Box::new(value)) });
        }
        self.expression()
    }

    fn expression(&mut self) -> Res<Expr> {
        let line = self.line();
        self.depth += 1;
        if self.depth > 200 {
            return self.error("an expression that is too deep");
        }
        let e = self.expression_inner(line);
        self.depth -= 1;
        e
    }

    fn expression_inner(&mut self, line: u32) -> Res<Expr> {
        if self.take_word("lambda") {
            let params = self.params(":", false)?;
            self.expect_op(":")?;
            let body = self.expression()?;
            return Ok(Expr { line, kind: ExprKind::Lambda(Rc::new(params), Rc::new(body)) });
        }
        if self.take_word("yield") {
            if let Some(y) = self.yields.last_mut() {
                *y = true;
            }
            let kind = if self.take_word("from") {
                ExprKind::YieldFrom(Box::new(self.expression()?))
            } else if self.at_end() || matches!(self.peek(), Token::Op(")" | "]" | "}" | "=")) {
                ExprKind::Yield(None)
            } else {
                ExprKind::Yield(Some(Box::new(self.expressions()?)))
            };
            return Ok(Expr { line, kind });
        }
        let then = self.or()?;
        if !self.take_word("if") {
            return Ok(then);
        }
        let test = self.or()?;
        self.expect_word("else")?;
        let other = self.expression()?;
        Ok(Expr { line, kind: ExprKind::If(Box::new(test), Box::new(then), Box::new(other)) })
    }

    fn or(&mut self) -> Res<Expr> {
        let line = self.line();
        let first = self.and()?;
        if !self.is_word("or") {
            return Ok(first);
        }
        let mut list = vec![first];
        while self.take_word("or") {
            list.push(self.and()?);
        }
        Ok(Expr { line, kind: ExprKind::Or(list) })
    }

    fn and(&mut self) -> Res<Expr> {
        let line = self.line();
        let first = self.not()?;
        if !self.is_word("and") {
            return Ok(first);
        }
        let mut list = vec![first];
        while self.take_word("and") {
            list.push(self.not()?);
        }
        Ok(Expr { line, kind: ExprKind::And(list) })
    }

    fn not(&mut self) -> Res<Expr> {
        let line = self.line();
        if self.take_word("not") {
            let e = self.not()?;
            return Ok(Expr { line, kind: ExprKind::Unary(UnaryOp::Not, Box::new(e)) });
        }
        let first = self.binary(0)?;
        let mut rest = Vec::new();
        while let Some(op) = self.comparison() {
            rest.push((op, self.binary(0)?));
        }
        Ok(if rest.is_empty() { first } else { Expr { line, kind: ExprKind::Compare(Box::new(first), rest) } })
    }

    fn comparison(&mut self) -> Option<CmpOp> {
        let (op, tokens) = match self.peek() {
            Token::Op("==") => (CmpOp::Eq, 1),
            Token::Op("!=") => (CmpOp::NotEq, 1),
            Token::Op("<") => (CmpOp::Lt, 1),
            Token::Op("<=") => (CmpOp::LtE, 1),
            Token::Op(">") => (CmpOp::Gt, 1),
            Token::Op(">=") => (CmpOp::GtE, 1),
            Token::Name(n) => match (&**n, self.peek_at(1)) {
                ("in", _) => (CmpOp::In, 1),
                ("not", Token::Name(m)) if &**m == "in" => (CmpOp::NotIn, 2),
                ("is", Token::Name(m)) if &**m == "not" => (CmpOp::IsNot, 2),
                ("is", _) => (CmpOp::Is, 1),
                _ => return None,
            },
            _ => return None,
        };
        self.at += tokens;
        Some(op)
    }

    /// `|`, `^`, `&`, shifts, sums and products, by how tightly they bind.
    fn binary(&mut self, level: usize) -> Res<Expr> {
        const LEVELS: &[&[(&str, BinOp)]] = &[
            &[("|", BinOp::BitOr)],
            &[("^", BinOp::BitXor)],
            &[("&", BinOp::BitAnd)],
            &[("<<", BinOp::LShift), (">>", BinOp::RShift)],
            &[("+", BinOp::Add), ("-", BinOp::Sub)],
            &[("*", BinOp::Mult), ("/", BinOp::Div), ("//", BinOp::FloorDiv), ("%", BinOp::Mod), ("@", BinOp::MatMult)],
        ];
        let Some(ops) = LEVELS.get(level) else { return self.unary() };
        let line = self.line();
        let mut left = self.binary(level + 1)?;
        while let Some((_, op)) = ops.iter().find(|o| self.is_op(o.0)) {
            self.at += 1;
            let right = self.binary(level + 1)?;
            left = Expr { line, kind: ExprKind::Binary(Box::new(left), *op, Box::new(right)) };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Res<Expr> {
        let line = self.line();
        for (sign, op) in [("-", UnaryOp::USub), ("+", UnaryOp::UAdd), ("~", UnaryOp::Invert)] {
            if self.take_op(sign) {
                let e = self.unary()?;
                return Ok(Expr { line, kind: ExprKind::Unary(op, Box::new(e)) });
            }
        }
        let base = self.primary()?;
        if self.take_op("**") {
            let power = self.unary()?;
            return Ok(Expr { line, kind: ExprKind::Binary(Box::new(base), BinOp::Pow, Box::new(power)) });
        }
        Ok(base)
    }

    fn primary(&mut self) -> Res<Expr> {
        let line = self.line();
        let mut e = self.atom()?;
        loop {
            let kind = if self.take_op(".") {
                ExprKind::Attribute(Box::new(e), self.name()?)
            } else if self.take_op("(") {
                let (args, keywords) = self.arguments()?;
                ExprKind::Call { func: Box::new(e), args, keywords }
            } else if self.take_op("[") {
                let index = self.index()?;
                self.expect_op("]")?;
                ExprKind::Subscript(Box::new(e), Box::new(index))
            } else {
                return Ok(e);
            };
            e = Expr { line, kind };
        }
    }

    /// What is between a call's brackets, the closing one too.
    #[allow(clippy::type_complexity)]
    fn arguments(&mut self) -> Res<(Vec<Expr>, Vec<(Option<Text>, Expr)>)> {
        let (mut args, mut keywords) = (Vec::new(), Vec::new());
        while !self.is_op(")") {
            if self.take_op("**") {
                keywords.push((None, self.expression()?));
            } else if let (Token::Name(n), Token::Op("=")) = (self.peek(), self.peek_at(1)) {
                let n = n.clone();
                self.at += 2;
                keywords.push((Some(n), self.expression()?));
            } else {
                let e = self.starred()?;
                if self.is_word("for") {
                    let line = e.line;
                    let kind = ExprKind::Comp {
                        kind: CompKind::Generator,
                        element: Box::new(e),
                        value: None,
                        generators: self.generators()?,
                    };
                    args.push(Expr { line, kind });
                } else {
                    args.push(e);
                }
            }
            if !self.take_op(",") {
                break;
            }
        }
        self.expect_op(")")?;
        Ok((args, keywords))
    }

    fn index(&mut self) -> Res<Expr> {
        let line = self.line();
        let first = self.slice()?;
        if !self.is_op(",") {
            return Ok(first);
        }
        let mut list = vec![first];
        while self.take_op(",") && !self.is_op("]") {
            list.push(self.slice()?);
        }
        Ok(Expr { line, kind: ExprKind::Tuple(list) })
    }

    fn slice(&mut self) -> Res<Expr> {
        let line = self.line();
        let part = |p: &mut Self| -> Res<Option<Box<Expr>>> {
            Ok(if matches!(p.peek(), Token::Op(":" | "]" | ",")) { None } else { Some(Box::new(p.starred()?)) })
        };
        let from = part(self)?;
        if !self.take_op(":") {
            return match from {
                Some(e) => Ok(*e),
                None => self.error("expected an index"),
            };
        }
        let to = part(self)?;
        let step = if self.take_op(":") { part(self)? } else { None };
        Ok(Expr { line, kind: ExprKind::Slice(from, to, step) })
    }

    fn generators(&mut self) -> Res<Vec<Comprehension>> {
        let mut list = Vec::new();
        while self.take_word("for") {
            let target = self.targets()?;
            self.expect_word("in")?;
            let iter = self.or()?;
            let mut ifs = Vec::new();
            while self.take_word("if") {
                // A test without `else`, so the next `if` isn't taken for a choice.
                ifs.push(self.or()?);
            }
            list.push(Comprehension { target, iter, ifs });
        }
        Ok(list)
    }

    fn atom(&mut self) -> Res<Expr> {
        let line = self.line();
        let kind = match self.next() {
            Token::Int(v) => ExprKind::Constant(Const::Int(v)),
            Token::Float(v) => ExprKind::Constant(Const::Float(v)),
            Token::Str(s) => {
                // Strings one after the other are one.
                let mut all = s;
                while let Token::Str(more) = self.peek() {
                    all = format!("{all}{more}").into();
                    self.at += 1;
                }
                ExprKind::Constant(Const::Str(all))
            }
            Token::Bytes(b) => ExprKind::Constant(Const::Bytes(b)),
            Token::Name(n) => match &*n {
                "None" => ExprKind::Constant(Const::None),
                "True" => ExprKind::Constant(Const::True),
                "False" => ExprKind::Constant(Const::False),
                w if KEYWORDS.contains(&w) => {
                    self.at -= 1;
                    return self.error("expected an expression");
                }
                _ => ExprKind::Name(n),
            },
            Token::Op("...") => ExprKind::Constant(Const::Ellipsis),
            Token::Op("(") => return self.brackets(line),
            Token::Op("[") => self.list("]", CompKind::List)?,
            Token::Op("{") => self.braces()?,
            _ => {
                self.at -= 1;
                return self.error("expected an expression");
            }
        };
        Ok(Expr { line, kind })
    }

    fn brackets(&mut self, line: u32) -> Res<Expr> {
        if self.take_op(")") {
            return Ok(Expr { line, kind: ExprKind::Tuple(Vec::new()) });
        }
        let first = self.starred()?;
        if self.is_word("for") {
            let generators = self.generators()?;
            self.expect_op(")")?;
            return Ok(Expr {
                line,
                kind: ExprKind::Comp { kind: CompKind::Generator, element: Box::new(first), value: None, generators },
            });
        }
        if self.take_op(")") {
            return Ok(first);
        }
        let mut list = vec![first];
        while self.take_op(",") && !self.is_op(")") {
            list.push(self.starred()?);
        }
        self.expect_op(")")?;
        Ok(Expr { line, kind: ExprKind::Tuple(list) })
    }

    /// The rest of a list or set.
    fn list(&mut self, close: &str, kind: CompKind) -> Res<ExprKind> {
        let mut list = Vec::new();
        while !self.is_op(close) {
            let e = self.starred()?;
            if list.is_empty() && self.is_word("for") {
                let generators = self.generators()?;
                self.expect_op(close)?;
                return Ok(ExprKind::Comp { kind, element: Box::new(e), value: None, generators });
            }
            list.push(e);
            if !self.take_op(",") {
                break;
            }
        }
        self.expect_op(close)?;
        Ok(if kind == CompKind::Set { ExprKind::Set(list) } else { ExprKind::List(list) })
    }

    fn braces(&mut self) -> Res<ExprKind> {
        if self.take_op("}") {
            return Ok(ExprKind::Dict(Vec::new()));
        }
        let start = self.at;
        if !self.is_op("**") {
            self.starred()?;
            if !self.is_op(":") {
                self.at = start;
                return self.list("}", CompKind::Set);
            }
            self.at = start;
        }
        let mut entries = Vec::new();
        while !self.is_op("}") {
            if self.take_op("**") {
                entries.push((None, self.binary(0)?));
            } else {
                let key = self.expression()?;
                self.expect_op(":")?;
                let value = self.expression()?;
                if entries.is_empty() && self.is_word("for") {
                    let generators = self.generators()?;
                    self.expect_op("}")?;
                    return Ok(ExprKind::Comp {
                        kind: CompKind::Dict,
                        element: Box::new(key),
                        value: Some(Box::new(value)),
                        generators,
                    });
                }
                entries.push((Some(key), value));
            }
            if !self.take_op(",") {
                break;
            }
        }
        self.expect_op("}")?;
        Ok(ExprKind::Dict(entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::dump;

    #[test]
    fn small_programs() {
        let d = |s: &str| dump(&parse(s).unwrap());
        assert_eq!(d("a\n"), "((Expr(Name a)))");
        assert_eq!(d("a = b = 1, 2\n"), "((Assign((Name a)(Name b))(Tuple((Constant 1)(Constant 2)))))");
        assert_eq!(d("not a in b\n"), "((Expr(Not(Compare(Name a) In(Name b)))))");
        assert_eq!(d("-a ** -b\n"), "((Expr(USub(Pow(Name a)(USub(Name b))))))");
        assert_eq!(d("match = 1\n"), "((Assign((Name match))(Constant 1)))");
        assert_eq!(d("x[1:, ::2]\n"), "((Expr(Subscript(Name x)(Tuple((Slice(Constant 1)--)(Slice--(Constant 2)))))))");
    }

    #[test]
    fn mistakes_are_reported() {
        for (source, line) in
            [("a b\n", 1), ("if a:\nb\n", 2), ("a = \n", 1), ("\n\nf(1\n", 4), ("for in x: pass\n", 1)]
        {
            let e = parse(source).unwrap_err();
            assert_eq!(e.line, line, "{source:?}: {e}");
        }
        assert!(parse(&"(".repeat(100_000)).is_err());
    }
}
