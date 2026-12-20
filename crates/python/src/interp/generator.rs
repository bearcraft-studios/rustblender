// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Generators: functions that stop at each `yield` and go on when asked.
//!
//! The rest of the interpreter walks down the program's tree, which can't stop half way. So the
//! statements around a `yield` are kept as a list of levels instead, and only statements without one
//! are walked. A `yield` has to be a statement's whole value: `yield v`, `x = yield v` or
//! `return (yield v)`, with `yield from` just as well; anywhere deeper it is an error.

use super::{Flow, Frame, Interp, Res};
use crate::ast::{Expr, ExprKind, Function, Stmt, StmtKind, Text};
use crate::value::{Kwargs, Native, Object, Value};
use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Gives values one after the other.
pub(super) enum Values {
    Items(std::vec::IntoIter<Value>),
    /// What is left of an iterator, the next one last.
    Iter(Rc<RefCell<Vec<Value>>>),
    Generator(Rc<dyn Object>),
}

impl Values {
    pub(super) fn of(py: &mut Interp, v: &Value) -> Res<Values> {
        Ok(match v {
            Value::Iter(i) => Values::Iter(i.clone()),
            Value::Object(o) if Generator::of(o).is_some() => Values::Generator(o.clone()),
            _ => Values::Items(py.iterate(v)?.into_iter()),
        })
    }

    pub(super) fn next(&mut self, py: &mut Interp, sent: Value) -> Res<Option<Value>> {
        match self {
            Values::Items(i) => Ok(i.next()),
            Values::Iter(i) => Ok(i.borrow_mut().pop()),
            Values::Generator(g) => match Generator::of(g) {
                Some(g) => g.next(py, sent),
                None => Ok(None),
            },
        }
    }

    /// What a generator returned, for `x = yield from g`.
    fn result(&self) -> Value {
        match self {
            Values::Generator(g) => Generator::of(g).map_or(Value::None, |g| g.state.borrow().result.clone()),
            _ => Value::None,
        }
    }
}

/// A block inside a statement.
#[derive(Clone, Copy)]
enum Part {
    Body,
    Else,
    Finally,
    Handler(usize),
    Case(usize),
}

enum Kind {
    /// The function itself, or a branch.
    Plain,
    For(Values),
    While,
    With(Vec<Value>),
    Try,
    /// What comes after a `try`'s body: its `finally` follows whatever happens.
    Guarded,
    /// What goes on after a `finally`.
    Finally(Option<Res<Flow>>),
}

struct Level {
    /// Which statement of the level before it belongs to.
    statement: usize,
    part: Part,
    /// The next statement.
    at: usize,
    kind: Kind,
}

/// Where the value given to a generator goes.
#[derive(Clone, Copy)]
enum Target {
    Nothing,
    Targets,
    Return,
}

enum Waiting {
    Start,
    Value(Target),
    From(Values, Target),
    Finished,
}

struct State {
    frame: Frame,
    levels: Vec<Level>,
    waiting: Waiting,
    result: Value,
}

/// What a statement with a `yield` in it did.
enum Did {
    Gave(Value),
    Went(Flow),
}

pub(super) struct Generator {
    name: Text,
    def: Rc<Function>,
    state: RefCell<State>,
    own: Weak<Generator>,
}

/// `break` and the like belong to a loop; these are the blocks a statement has.
fn inner(s: &Stmt, part: Part) -> &[Stmt] {
    match (&s.kind, part) {
        (StmtKind::If(_, body, _) | StmtKind::For(_, _, body, _) | StmtKind::While(_, body, _), Part::Body)
        | (StmtKind::With(_, body) | StmtKind::Try { body, .. }, Part::Body)
        | (StmtKind::If(_, _, body) | StmtKind::For(_, _, _, body) | StmtKind::While(_, _, body), Part::Else)
        | (StmtKind::Try { orelse: body, .. }, Part::Else)
        | (StmtKind::Try { finalbody: body, .. }, Part::Finally) => body,
        (StmtKind::Try { handlers, .. }, Part::Handler(i)) => handlers.get(i).map_or(&[], |h| &h.body),
        (StmtKind::Match(_, cases), Part::Case(i)) => cases.get(i).map_or(&[], |c| &c.body),
        _ => &[],
    }
}

fn block<'d>(def: &'d Function, levels: &[Level]) -> &'d [Stmt] {
    let mut b: &'d [Stmt] = &def.body;
    for l in levels.iter().skip(1) {
        b = b.get(l.statement).map_or(&[], |s| inner(s, l.part));
    }
    b
}

fn gives(e: &Expr) -> bool {
    matches!(e.kind, ExprKind::Yield(_) | ExprKind::YieldFrom(_))
}

/// Whether a statement has a `yield` of this function in it.
fn has_yield(s: &Stmt) -> bool {
    let any = |b: &[Stmt]| b.iter().any(has_yield);
    match &s.kind {
        StmtKind::Expr(e) | StmtKind::Assign(_, e) | StmtKind::Return(Some(e)) => gives(e),
        StmtKind::If(_, a, b) | StmtKind::For(_, _, a, b) | StmtKind::While(_, a, b) => any(a) || any(b),
        StmtKind::With(_, body) => any(body),
        StmtKind::Try { body, handlers, orelse, finalbody } => {
            any(body) || any(orelse) || any(finalbody) || handlers.iter().any(|h| any(&h.body))
        }
        StmtKind::Match(_, cases) => cases.iter().any(|c| any(&c.body)),
        _ => false,
    }
}

impl State {
    fn push(&mut self, part: Part, at: usize, kind: Kind) {
        let statement = self.levels.last().map_or(0, |l| l.at.saturating_sub(1));
        self.levels.push(Level { statement, part, at, kind });
    }

    /// The statement a level is inside of.
    fn around<'d>(&self, def: &'d Function) -> Option<&'d Stmt> {
        let (last, before) = self.levels.split_last()?;
        block(def, before).get(last.statement)
    }

    /// Runs to the next `yield`: the value given, or none at the end.
    fn resume(&mut self, py: &mut Interp, def: &Function, sent: Value) -> Res<Option<Value>> {
        let mut flow = match std::mem::replace(&mut self.waiting, Waiting::Finished) {
            Waiting::Finished => return Ok(None),
            Waiting::Start if !matches!(sent, Value::None) => {
                self.waiting = Waiting::Start;
                return py.error("TypeError", "can't send non-None value to a just-started generator");
            }
            Waiting::Start => Ok(Flow::Next),
            Waiting::Value(into) => self.take(py, def, into, sent),
            Waiting::From(mut source, into) => match source.next(py, sent) {
                Ok(Some(v)) => {
                    self.waiting = Waiting::From(source, into);
                    return Ok(Some(v));
                }
                Ok(None) => self.take(py, def, into, source.result()),
                Err(e) => Err(e),
            },
        };
        loop {
            if !matches!(flow, Ok(Flow::Next)) {
                if let Some(end) = self.leave(py, def, flow)? {
                    self.result = end;
                    return Ok(None);
                }
                flow = Ok(Flow::Next);
                continue;
            }
            let next = self.levels.last().and_then(|l| block(def, &self.levels).get(l.at));
            let Some(s) = next else {
                if let Some(end) = self.leave(py, def, Ok(Flow::Next))? {
                    self.result = end;
                    return Ok(None);
                }
                continue;
            };
            if let Some(l) = self.levels.last_mut() {
                l.at += 1;
            }
            self.frame.line = s.line;
            flow = if has_yield(s) {
                match self.enter(py, def, s) {
                    Ok(Did::Gave(v)) => return Ok(Some(v)),
                    Ok(Did::Went(f)) => Ok(f),
                    Err(e) => Err(e),
                }
            } else {
                py.exec(&mut self.frame, s)
            };
        }
    }

    /// Puts the value a `yield` came back with where it belongs.
    fn take(&mut self, py: &mut Interp, def: &Function, into: Target, value: Value) -> Res<Flow> {
        match into {
            Target::Nothing => {}
            Target::Return => return Ok(Flow::Return(value)),
            Target::Targets => {
                let at = self.levels.last().map_or(0, |l| l.at.saturating_sub(1));
                if let Some(StmtKind::Assign(targets, _)) = block(def, &self.levels).get(at).map(|s| &s.kind) {
                    for t in targets {
                        py.assign(&mut self.frame, t, value.clone())?;
                    }
                }
            }
        }
        Ok(Flow::Next)
    }

    fn give(&mut self, py: &mut Interp, def: &Function, e: &Expr, into: Target) -> Res<Did> {
        match &e.kind {
            ExprKind::Yield(v) => {
                let v = match v {
                    Some(v) => py.eval(&mut self.frame, v)?,
                    None => Value::None,
                };
                self.waiting = Waiting::Value(into);
                Ok(Did::Gave(v))
            }
            ExprKind::YieldFrom(v) => {
                let v = py.eval(&mut self.frame, v)?;
                let mut source = Values::of(py, &v)?;
                if let Some(v) = source.next(py, Value::None)? {
                    self.waiting = Waiting::From(source, into);
                    return Ok(Did::Gave(v));
                }
                self.take(py, def, into, source.result()).map(Did::Went)
            }
            _ => Ok(Did::Went(Flow::Next)),
        }
    }

    /// Begins a statement that has a `yield` in it.
    fn enter(&mut self, py: &mut Interp, def: &Function, s: &Stmt) -> Res<Did> {
        // A loop starts as if it had just gone round.
        const ROUND: usize = usize::MAX;
        match &s.kind {
            StmtKind::Expr(e) => return self.give(py, def, e, Target::Nothing),
            StmtKind::Assign(_, e) => return self.give(py, def, e, Target::Targets),
            StmtKind::Return(Some(e)) => return self.give(py, def, e, Target::Return),
            StmtKind::If(test, ..) => {
                let t = py.eval(&mut self.frame, test)?;
                let part = if py.truth(&t)? { Part::Body } else { Part::Else };
                self.push(part, 0, Kind::Plain);
            }
            StmtKind::For(_, iter, ..) => {
                let all = py.eval(&mut self.frame, iter)?;
                let source = Values::of(py, &all)?;
                self.push(Part::Body, ROUND, Kind::For(source));
            }
            StmtKind::While(..) => self.push(Part::Body, ROUND, Kind::While),
            StmtKind::With(items, _) => {
                let mut managers = Vec::with_capacity(items.len());
                for (e, name) in items {
                    let m = py.eval(&mut self.frame, e)?;
                    let entered = py.call_method(&m, "__enter__", &[])?;
                    if let Some(n) = name {
                        py.assign(&mut self.frame, n, entered)?;
                    }
                    managers.push(m);
                }
                self.push(Part::Body, 0, Kind::With(managers));
            }
            StmtKind::Try { .. } => self.push(Part::Body, 0, Kind::Try),
            StmtKind::Match(subject, cases) => {
                let v = py.eval(&mut self.frame, subject)?;
                if let Some(i) = py.matching_case(&mut self.frame, &v, cases)? {
                    self.push(Part::Case(i), 0, Kind::Plain);
                }
            }
            _ => return py.error("NotImplementedError", "a yield in such a statement isn't supported"),
        }
        Ok(Did::Went(Flow::Next))
    }

    /// Goes out of levels until one goes on; the returned value at the end of the function.
    fn leave(&mut self, py: &mut Interp, def: &Function, mut flow: Res<Flow>) -> Res<Option<Value>> {
        loop {
            if self.levels.len() <= 1 {
                return flow.map(|f| if let Flow::Return(v) = f { Some(v) } else { Some(Value::None) });
            }
            let around = self.around(def).map(|s| &s.kind);
            let Some(mut top) = self.levels.pop() else { return Ok(Some(Value::None)) };
            match (&mut top.kind, around) {
                (Kind::For(source), Some(StmtKind::For(target, ..))) => match flow {
                    Ok(Flow::Next | Flow::Continue) => match source.next(py, Value::None) {
                        Ok(Some(v)) => {
                            flow = py.assign(&mut self.frame, target, v).map(|()| Flow::Next);
                            if flow.is_ok() {
                                top.at = 0;
                                self.levels.push(top);
                                return Ok(None);
                            }
                        }
                        Ok(None) => {
                            self.levels.push(Level { part: Part::Else, at: 0, kind: Kind::Plain, ..top });
                            return Ok(None);
                        }
                        Err(e) => flow = Err(e),
                    },
                    Ok(Flow::Break) => return Ok(None),
                    _ => {}
                },
                (Kind::While, Some(StmtKind::While(test, ..))) => match flow {
                    Ok(Flow::Next | Flow::Continue) => {
                        match py.eval(&mut self.frame, test).and_then(|t| py.truth(&t)) {
                            Ok(true) => top.at = 0,
                            Ok(false) => (top.at, top.part, top.kind) = (0, Part::Else, Kind::Plain),
                            Err(e) => {
                                flow = Err(e);
                                continue;
                            }
                        }
                        self.levels.push(top);
                        return Ok(None);
                    }
                    Ok(Flow::Break) => return Ok(None),
                    _ => {}
                },
                (Kind::With(managers), _) => {
                    while let Some(m) = managers.pop() {
                        flow = py.exit(&m, flow);
                    }
                }
                (Kind::Try, Some(StmtKind::Try { handlers, .. })) => match flow {
                    Err(e) => {
                        flow = match py.handler(&mut self.frame, handlers, &e) {
                            Ok(Some(i)) => {
                                (top.at, top.part, top.kind) = (0, Part::Handler(i), Kind::Guarded);
                                self.levels.push(top);
                                return Ok(None);
                            }
                            Ok(None) => Err(e),
                            Err(e) => Err(e),
                        };
                        (top.at, top.part, top.kind) = (0, Part::Finally, Kind::Finally(Some(flow)));
                        self.levels.push(top);
                        return Ok(None);
                    }
                    Ok(Flow::Next) => {
                        (top.at, top.part, top.kind) = (0, Part::Else, Kind::Guarded);
                        self.levels.push(top);
                        return Ok(None);
                    }
                    flow => {
                        (top.at, top.part, top.kind) = (0, Part::Finally, Kind::Finally(Some(flow)));
                        self.levels.push(top);
                        return Ok(None);
                    }
                },
                (Kind::Guarded, _) => {
                    (top.at, top.part, top.kind) = (0, Part::Finally, Kind::Finally(Some(flow)));
                    self.levels.push(top);
                    return Ok(None);
                }
                (Kind::Finally(after), _) => {
                    if matches!(flow, Ok(Flow::Next)) {
                        flow = after.take().unwrap_or(Ok(Flow::Next));
                    }
                }
                _ => {}
            }
            if matches!(flow, Ok(Flow::Next)) {
                return Ok(None);
            }
        }
    }
}

impl Generator {
    pub(super) fn value(name: Text, def: Rc<Function>, frame: Frame) -> Value {
        let levels = vec![Level { statement: 0, part: Part::Body, at: 0, kind: Kind::Plain }];
        let state = State { frame, levels, waiting: Waiting::Start, result: Value::None };
        Value::Object(Rc::new_cyclic(|own| Generator { name, def, state: RefCell::new(state), own: own.clone() }))
    }

    pub(super) fn of(o: &Rc<dyn Object>) -> Option<&Generator> {
        o.as_any().downcast_ref()
    }

    /// The next value, with one for the `yield` it waits at.
    pub(super) fn next(&self, py: &mut Interp, sent: Value) -> Res<Option<Value>> {
        let Ok(mut state) = self.state.try_borrow_mut() else {
            return py.error("ValueError", "generator already executing");
        };
        let state = &mut *state;
        state.resume(py, &self.def, sent).map_err(|mut e| {
            state.waiting = Waiting::Finished;
            e.trace.push((self.name.clone(), state.frame.globals.name.clone(), state.frame.line));
            e
        })
    }

    fn method(&self, name: &str, call: fn(&Generator, &mut Interp, &[Value]) -> Res<Value>) -> Value {
        let own = self.own.clone();
        let call = move |py: &mut Interp, args: &[Value], _: Kwargs<'_>| match own.upgrade() {
            Some(g) => call(&g, py, args),
            None => Ok(Value::None),
        };
        Value::Native(Rc::new(Native { name: name.into(), call: Box::new(call), method: false }))
    }

    fn step(&self, py: &mut Interp, sent: Value) -> Res<Value> {
        match self.next(py, sent)? {
            Some(v) => Ok(v),
            None => py.error("StopIteration", ""),
        }
    }
}

impl Object for Generator {
    fn type_name(&self) -> Text {
        "generator".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        Ok(match &**name {
            "send" => Some(self.method("send", |g, py, args| g.step(py, args.first().cloned().unwrap_or(Value::None)))),
            "__next__" => Some(self.method("__next__", |g, py, _| g.step(py, Value::None))),
            "close" => Some(self.method("close", |g, _, _| {
                if let Ok(mut s) = g.state.try_borrow_mut() {
                    s.waiting = Waiting::Finished;
                }
                Ok(Value::None)
            })),
            _ => None,
        })
    }

    fn items(&self, py: &mut Interp) -> Res<Option<Vec<Value>>> {
        let mut all = Vec::new();
        while let Some(v) = self.next(py, Value::None)? {
            all.push(v);
        }
        Ok(Some(all))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
