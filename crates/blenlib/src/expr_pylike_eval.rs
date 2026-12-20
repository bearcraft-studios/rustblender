// SPDX-FileCopyrightText: 2018 Blender Authors, Alexander Gavrilov. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/expr_pylike_eval.cc (v5.3.1).

//! A small evaluator for the Python expressions that need nothing but numbers: what most drivers
//! are written in, so they run without Python.
//!
//! - Identifiers in ASCII, decimal and floating point literals, `pi`, `True`, `False`.
//! - `+ - * / == != < <= > >= and or not` and `a if b else c`.
//! - `min max radians degrees abs fabs floor ceil trunc round int sin cos tan asin acos atan atan2
//!   exp log sqrt pow fmod lerp clamp smoothstep`.
//!
//! The original asks the processor's floating point status whether a division by zero or a domain
//! error happened anywhere in an expression. Rust has no portable way to read it, so each
//! operation here says itself what the processor would have flagged ([`Faults`]).

use std::f64::consts::PI;

/// `eExprPyLike_EvalStatus`, the failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalError {
    /// The expression never parsed.
    Invalid,
    /// `EXPR_PYLIKE_FATAL_ERROR`: a bug or a missing parameter, not a user's mistake.
    Fatal,
    DivByZero,
    /// A math domain error.
    Math,
}

/// The floating point exceptions the evaluator looks at (`FE_DIVBYZERO`, `FE_INVALID`).
#[derive(Debug, Clone, Copy, Default)]
struct Faults {
    div_by_zero: bool,
    invalid: bool,
}

impl Faults {
    /// An operation that made `r` out of `args`: NaN out of numbers is an invalid operation.
    fn made<const N: usize>(&mut self, r: f64, args: [f64; N]) -> f64 {
        self.invalid |= r.is_nan() && !args.iter().any(|a| a.is_nan());
        r
    }

    /// Ordered comparisons (`<`, `>`...) of a NaN are invalid operations; `==` is not.
    fn compared(&mut self, a: f64, b: f64) {
        self.invalid |= a.is_nan() || b.is_nan();
    }

    fn div(&mut self, a: f64, b: f64) -> f64 {
        self.div_by_zero |= b == 0.0 && a.is_finite() && a != 0.0;
        self.made(a / b, [a, b])
    }

    fn log(&mut self, a: f64) -> f64 {
        self.div_by_zero |= a == 0.0;
        self.made(a.ln(), [a])
    }

    fn clamp(&mut self, mut v: f64, min: f64, max: f64) -> f64 {
        self.compared(v, min);
        if v < min {
            v = min;
        } else {
            self.compared(v, max);
            if v > max {
                v = max;
            }
        }
        v
    }

    fn any(self) -> bool {
        self.div_by_zero || self.invalid
    }
}

type UnaryOp = fn(&mut Faults, f64) -> f64;
type BinaryOp = fn(&mut Faults, f64, f64) -> f64;
type TernaryOp = fn(&mut Faults, f64, f64, f64) -> f64;

#[derive(Clone, Copy)]
enum Func {
    Unary(UnaryOp),
    Binary(BinaryOp),
    Ternary(TernaryOp),
}

impl Func {
    fn arg_count(self) -> usize {
        match self {
            Func::Unary(_) => 1,
            Func::Binary(_) => 2,
            Func::Ternary(_) => 3,
        }
    }
}

/// One instruction of the stack machine. Jumps hold how many instructions to skip.
#[derive(Clone, Copy)]
enum Op {
    /// `(-> value)`.
    Const(f64),
    Func1(UnaryOp),
    Func2(BinaryOp),
    Func3(TernaryOp),
    /// `(-> params[i])`.
    Parameter(usize),
    /// `(a b c... -> min)` of that many.
    Min(usize),
    Max(usize),
    Jmp(usize),
    /// `(a -> )`, jump if not `a`.
    JmpElse(usize),
    /// `(a -> a JUMP) if a else (a -> )`.
    JmpOr(usize),
    /// `(a -> a JUMP) if not a else (a -> )`.
    JmpAnd(usize),
    /// `(a b -> 0 JUMP) if not cmp(a, b) else (a b -> b)`, for `a < b < c`.
    CmpChain(BinaryOp, usize),
}

/// A parsed expression (`ExprPyLike_Parsed`). One that failed to parse is kept too, so that the
/// failure can be remembered; it is [not valid](Expression::is_valid).
#[derive(Clone, Default)]
pub struct Expression {
    ops: Vec<Op>,
    max_stack: usize,
}

impl std::fmt::Debug for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Expression({} instructions, stack {})", self.ops.len(), self.max_stack)
    }
}

impl Expression {
    /// `BLI_expr_pylike_parse`: parses `expression`, whose identifiers may be any of `param_names`
    /// (the last of two equal names wins).
    #[must_use]
    pub fn parse(expression: &str, param_names: &[&str]) -> Expression {
        let mut p = Parser {
            param_names,
            src: expression.as_bytes(),
            at: 0,
            token: Token::End,
            last_jmp: 0,
            ops: Vec::new(),
            stack: 0,
            max_stack: 0,
        };
        if p.next_token().is_some() && p.expr().is_some() && p.token == Token::End {
            Expression { ops: p.ops, max_stack: p.max_stack }
        } else {
            Expression::default()
        }
    }

    /// `BLI_expr_pylike_is_valid`.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.ops.is_empty()
    }

    /// `BLI_expr_pylike_is_constant`.
    #[must_use]
    pub fn is_constant(&self) -> bool {
        matches!(self.ops.as_slice(), [Op::Const(_)])
    }

    /// `BLI_expr_pylike_is_using_param`.
    #[must_use]
    pub fn is_using_param(&self, index: usize) -> bool {
        self.ops.iter().any(|op| matches!(op, Op::Parameter(i) if *i == index))
    }

    /// `BLI_expr_pylike_eval`. The value is also given with an error, as the original writes it.
    pub fn eval(&self, params: &[f64]) -> Result<f64, (EvalError, f64)> {
        if !self.is_valid() {
            return Err((EvalError::Invalid, 0.0));
        }
        if self.max_stack == 0 || self.max_stack > 1000 {
            return Err((EvalError::Fatal, 0.0));
        }
        let mut small = [0.0f64; 32];
        let mut big = Vec::new();
        let cells = match small.get_mut(..self.max_stack) {
            Some(s) => s,
            None => {
                big.resize(self.max_stack, 0.0);
                big.as_mut_slice()
            }
        };
        let mut faults = Faults::default();
        let value = run(&self.ops, &mut Stack { cells, len: 0 }, params, &mut faults).ok_or((EvalError::Fatal, 0.0))?;
        if faults.invalid {
            Err((EvalError::Math, value))
        } else if faults.div_by_zero {
            Err((EvalError::DivByZero, value))
        } else {
            Ok(value)
        }
    }
}

struct Stack<'a> {
    cells: &'a mut [f64],
    len: usize,
}

impl Stack<'_> {
    fn push(&mut self, v: f64) -> Option<()> {
        *self.cells.get_mut(self.len)? = v;
        self.len += 1;
        Some(())
    }

    fn pop(&mut self) -> Option<f64> {
        self.len = self.len.checked_sub(1)?;
        self.cells.get(self.len).copied()
    }

    fn top(&self) -> Option<f64> {
        self.cells.get(self.len.checked_sub(1)?).copied()
    }
}

/// Runs the instructions; `None` is the original's fatal error.
fn run(ops: &[Op], stack: &mut Stack<'_>, params: &[f64], faults: &mut Faults) -> Option<f64> {
    let mut pc = 0;
    while let Some(op) = ops.get(pc) {
        match *op {
            Op::Const(v) => stack.push(v)?,
            Op::Parameter(i) => stack.push(*params.get(i)?)?,
            Op::Func1(f) => {
                let a = stack.pop()?;
                stack.push(f(faults, a))?;
            }
            Op::Func2(f) => {
                let b = stack.pop()?;
                let a = stack.pop()?;
                stack.push(f(faults, a, b))?;
            }
            Op::Func3(f) => {
                let c = stack.pop()?;
                let b = stack.pop()?;
                let a = stack.pop()?;
                stack.push(f(faults, a, b, c))?;
            }
            Op::Min(n) | Op::Max(n) => {
                let max = matches!(op, Op::Max(_));
                let mut b = stack.pop()?;
                for _ in 1..n {
                    let a = stack.pop()?;
                    faults.compared(a, b);
                    let beaten = if max { a < b } else { a > b };
                    if !beaten {
                        b = a;
                    }
                }
                stack.push(b)?;
            }
            Op::Jmp(n) => pc += n,
            Op::JmpElse(n) => {
                if stack.pop()? == 0.0 {
                    pc += n;
                }
            }
            Op::JmpOr(n) | Op::JmpAnd(n) => {
                let yes = stack.top()? != 0.0;
                if yes == matches!(op, Op::JmpOr(_)) {
                    pc += n;
                } else {
                    stack.pop()?;
                }
            }
            Op::CmpChain(cmp, n) => {
                let b = stack.pop()?;
                let a = stack.pop()?;
                if cmp(faults, a, b) == 0.0 {
                    stack.push(0.0)?;
                    pc += n;
                } else {
                    stack.push(b)?;
                }
            }
        }
        pc += 1;
    }
    let v = stack.pop()?;
    (stack.len == 0 && pc == ops.len()).then_some(v)
}

fn truth(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

// The operators.

fn op_negate(_: &mut Faults, a: f64) -> f64 {
    -a
}

fn op_mul(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.made(a * b, [a, b])
}

fn op_div(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.div(a, b)
}

fn op_add(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.made(a + b, [a, b])
}

fn op_sub(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.made(a - b, [a, b])
}

fn op_not(_: &mut Faults, a: f64) -> f64 {
    truth(a == 0.0)
}

fn op_eq(_: &mut Faults, a: f64, b: f64) -> f64 {
    truth(a == b)
}

fn op_ne(_: &mut Faults, a: f64, b: f64) -> f64 {
    truth(a != b)
}

fn op_lt(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.compared(a, b);
    truth(a < b)
}

fn op_le(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.compared(a, b);
    truth(a <= b)
}

fn op_gt(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.compared(a, b);
    truth(a > b)
}

fn op_ge(f: &mut Faults, a: f64, b: f64) -> f64 {
    f.compared(a, b);
    truth(a >= b)
}

fn op_smoothstep(f: &mut Faults, a: f64, b: f64, x: f64) -> f64 {
    let (n, d) = (op_sub(f, x, a), op_sub(f, b, a));
    let t = f.div(n, d);
    let t = f.clamp(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The functions by name, in the original's order: a name with several argument counts appears
/// several times.
static BUILTIN_OPS: &[(&str, Func)] = &[
    ("radians", Func::Unary(|_, a| a * PI / 180.0)),
    ("degrees", Func::Unary(|_, a| a * 180.0 / PI)),
    ("abs", Func::Unary(|_, a| a.abs())),
    ("fabs", Func::Unary(|_, a| a.abs())),
    ("floor", Func::Unary(|_, a| a.floor())),
    ("ceil", Func::Unary(|_, a| a.ceil())),
    ("trunc", Func::Unary(|_, a| a.trunc())),
    ("round", Func::Unary(|_, a| a.round())),
    ("int", Func::Unary(|_, a| a.trunc())),
    ("sin", Func::Unary(|f, a| f.made(a.sin(), [a]))),
    ("cos", Func::Unary(|f, a| f.made(a.cos(), [a]))),
    ("tan", Func::Unary(|f, a| f.made(a.tan(), [a]))),
    ("asin", Func::Unary(|f, a| f.made(a.asin(), [a]))),
    ("acos", Func::Unary(|f, a| f.made(a.acos(), [a]))),
    ("atan", Func::Unary(|_, a| a.atan())),
    ("atan2", Func::Binary(|_, a, b| a.atan2(b))),
    ("exp", Func::Unary(|_, a| a.exp())),
    ("log", Func::Unary(Faults::log)),
    (
        "log",
        Func::Binary(|f, a, b| {
            let (a, b) = (f.log(a), f.log(b));
            f.div(a, b)
        }),
    ),
    ("sqrt", Func::Unary(|f, a| f.made(a.sqrt(), [a]))),
    (
        "pow",
        Func::Binary(|f, a, b| {
            f.div_by_zero |= a == 0.0 && b < 0.0 && b.is_finite();
            f.made(a.powf(b), [a, b])
        }),
    ),
    ("fmod", Func::Binary(|f, a, b| f.made(a % b, [a, b]))),
    (
        "lerp",
        Func::Ternary(|f, a, b, x| {
            let l = op_mul(f, a, 1.0 - x);
            let r = op_mul(f, b, x);
            op_add(f, l, r)
        }),
    ),
    ("clamp", Func::Unary(|f, a| f.clamp(a, 0.0, 1.0))),
    ("clamp", Func::Ternary(Faults::clamp)),
    ("smoothstep", Func::Ternary(op_smoothstep)),
];

#[derive(Clone, Debug, PartialEq)]
enum Token {
    End,
    Id(String),
    Number(f64),
    /// A single character that means itself.
    Char(u8),
    Ge,
    Le,
    Ne,
    Eq,
    And,
    Or,
    Not,
    If,
    Else,
}

const TOKEN_CHARACTERS: &[u8] = b"~`!@#$%^&*+-=/\\?:;<>(){}[]|.,\"'";

struct Parser<'a> {
    param_names: &'a [&'a str],
    src: &'a [u8],
    at: usize,
    token: Token,
    /// Instructions before this one are jump targets and must not be folded into.
    last_jmp: usize,
    ops: Vec<Op>,
    stack: usize,
    max_stack: usize,
}

/// `isspace` in the C locale.
fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t'..=b'\r')
}

/// The parser's methods give `None` where the original's return false: a syntax error.
impl<'a> Parser<'a> {
    fn peek(&self, ahead: usize) -> u8 {
        self.src.get(self.at + ahead).copied().unwrap_or(0)
    }

    fn take_while(&mut self, f: impl Fn(u8) -> bool) -> &'a [u8] {
        let rest = self.src.get(self.at..).unwrap_or(&[]);
        let n = rest.iter().position(|&c| !f(c)).unwrap_or(rest.len());
        self.at += n;
        rest.get(..n).unwrap_or(&[])
    }

    /// `parse_next_token`.
    fn next_token(&mut self) -> Option<()> {
        self.take_while(is_space);
        let c = self.peek(0);
        self.token = if c == 0 {
            Token::End
        } else if c.is_ascii_digit() || (c == b'.' && self.peek(1).is_ascii_digit()) {
            self.number()?
        } else if self.peek(1) == b'=' && b"!=><".contains(&c) {
            self.at += 2;
            match c {
                b'!' => Token::Ne,
                b'=' => Token::Eq,
                b'>' => Token::Ge,
                _ => Token::Le,
            }
        } else if TOKEN_CHARACTERS.contains(&c) {
            self.at += 1;
            Token::Char(c)
        } else if c.is_ascii_alphabetic() || c == b'_' {
            match self.take_while(|c| c.is_ascii_alphanumeric() || c == b'_') {
                b"and" => Token::And,
                b"or" => Token::Or,
                b"not" => Token::Not,
                b"if" => Token::If,
                b"else" => Token::Else,
                id => Token::Id(String::from_utf8_lossy(id).into_owned()),
            }
        } else {
            return None;
        };
        Some(())
    }

    fn number(&mut self) -> Option<Token> {
        let start = self.at;
        let mut is_float = false;
        let whole = self.take_while(|c| c.is_ascii_digit());
        if self.peek(0) == b'.' {
            is_float = true;
            self.at += 1;
            self.take_while(|c| c.is_ascii_digit());
        }
        if matches!(self.peek(0), b'e' | b'E') {
            is_float = true;
            self.at += 1;
            if matches!(self.peek(0), b'+' | b'-') {
                self.at += 1;
            }
            if self.take_while(|c| c.is_ascii_digit()).is_empty() {
                return None;
            }
        }
        // Forbid C-style octal constants.
        if !is_float && whole.first() == Some(&b'0') && whole.iter().any(|&c| c != b'0') {
            return None;
        }
        let text = std::str::from_utf8(self.src.get(start..self.at)?).ok()?;
        Some(Token::Number(text.parse().ok()?))
    }

    /// `parse_add_op`.
    fn add_op(&mut self, op: Op, grow: usize, shrink: usize) {
        self.stack = (self.stack + grow).saturating_sub(shrink);
        self.max_stack = self.max_stack.max(self.stack);
        self.ops.push(op);
    }

    /// `parse_add_jump`: returns the index for [`Parser::set_jump`].
    fn add_jump(&mut self, op: Op) -> usize {
        self.add_op(op, 0, 1);
        self.last_jmp = self.ops.len();
        self.last_jmp
    }

    /// `parse_set_jump`: the jump added as `jump` goes to the next instruction to be added.
    fn set_jump(&mut self, jump: usize) {
        self.last_jmp = self.ops.len();
        let skip = self.ops.len().saturating_sub(jump);
        if let Some(Op::Jmp(n) | Op::JmpElse(n) | Op::JmpOr(n) | Op::JmpAnd(n) | Op::CmpChain(_, n)) =
            jump.checked_sub(1).and_then(|i| self.ops.get_mut(i))
        {
            *n = skip;
        }
    }

    /// `parse_add_func`: adds a call, or folds it when its arguments are constants and it raises
    /// nothing.
    fn add_func(&mut self, func: Func) {
        let n = func.arg_count();
        let start = self.ops.len().saturating_sub(n);
        if self.ops.len() - self.last_jmp.min(self.ops.len()) >= n {
            let mut faults = Faults::default();
            let folded = match (func, self.ops.get(start..)) {
                (Func::Unary(f), Some([Op::Const(a)])) => Some(f(&mut faults, *a)),
                (Func::Binary(f), Some([Op::Const(a), Op::Const(b)])) => Some(f(&mut faults, *a, *b)),
                (Func::Ternary(f), Some([Op::Const(a), Op::Const(b), Op::Const(c)])) => {
                    Some(f(&mut faults, *a, *b, *c))
                }
                _ => None,
            };
            if let Some(v) = folded.filter(|_| !faults.any()) {
                self.ops.truncate(start);
                self.ops.push(Op::Const(v));
                self.stack = self.stack.saturating_sub(n - 1);
                return;
            }
        }
        let op = match func {
            Func::Unary(f) => Op::Func1(f),
            Func::Binary(f) => Op::Func2(f),
            Func::Ternary(f) => Op::Func3(f),
        };
        self.add_op(op, 0, n - 1);
    }

    /// `parse_function_args`: how many arguments were in the parentheses.
    fn function_args(&mut self) -> Option<usize> {
        self.next_token()?;
        if self.token != Token::Char(b'(') {
            return None;
        }
        self.next_token()?;
        let mut count = 0;
        loop {
            self.expr()?;
            count += 1;
            match self.token {
                Token::Char(b',') => self.next_token()?,
                Token::Char(b')') => {
                    self.next_token()?;
                    return Some(count);
                }
                _ => return None,
            }
        }
    }

    fn unary(&mut self) -> Option<()> {
        match std::mem::replace(&mut self.token, Token::End) {
            Token::Char(b'+') => {
                self.next_token()?;
                self.unary()
            }
            Token::Char(b'-') => {
                self.next_token()?;
                self.unary()?;
                self.add_func(Func::Unary(op_negate));
                Some(())
            }
            Token::Char(b'(') => {
                self.next_token()?;
                self.expr()?;
                if self.token != Token::Char(b')') {
                    return None;
                }
                self.next_token()
            }
            Token::Number(v) => {
                self.add_op(Op::Const(v), 1, 0);
                self.next_token()
            }
            Token::Id(id) => {
                if let Some(i) = self.param_names.iter().rposition(|n| *n == id) {
                    self.add_op(Op::Parameter(i), 1, 0);
                    return self.next_token();
                }
                let constant = match id.as_str() {
                    "pi" => Some(PI),
                    "True" => Some(1.0),
                    "False" => Some(0.0),
                    _ => None,
                };
                if let Some(v) = constant {
                    self.add_op(Op::Const(v), 1, 0);
                    return self.next_token();
                }
                if BUILTIN_OPS.iter().any(|(name, _)| *name == id) {
                    let args = self.function_args()?;
                    let (_, func) = BUILTIN_OPS.iter().find(|(name, f)| *name == id && f.arg_count() == args)?;
                    self.add_func(*func);
                    return Some(());
                }
                if id == "min" || id == "max" {
                    let count = self.function_args()?;
                    self.add_op(if id == "min" { Op::Min(count) } else { Op::Max(count) }, 0, count - 1);
                    return Some(());
                }
                None
            }
            _ => None,
        }
    }

    fn mul(&mut self) -> Option<()> {
        self.unary()?;
        loop {
            let op: BinaryOp = match self.token {
                Token::Char(b'*') => op_mul,
                Token::Char(b'/') => op_div,
                _ => return Some(()),
            };
            self.next_token()?;
            self.unary()?;
            self.add_func(Func::Binary(op));
        }
    }

    fn add(&mut self) -> Option<()> {
        self.mul()?;
        loop {
            let op: BinaryOp = match self.token {
                Token::Char(b'+') => op_add,
                Token::Char(b'-') => op_sub,
                _ => return Some(()),
            };
            self.next_token()?;
            self.mul()?;
            self.add_func(Func::Binary(op));
        }
    }

    /// `parse_get_cmp_func`.
    fn cmp_func(&self) -> Option<BinaryOp> {
        match self.token {
            Token::Eq => Some(op_eq),
            Token::Ne => Some(op_ne),
            Token::Char(b'>') => Some(op_gt),
            Token::Ge => Some(op_ge),
            Token::Char(b'<') => Some(op_lt),
            Token::Le => Some(op_le),
            _ => None,
        }
    }

    fn cmp_chain(&mut self, func: BinaryOp) -> Option<()> {
        match self.cmp_func() {
            Some(next) => {
                self.add_op(Op::CmpChain(func, 0), 0, 1);
                self.last_jmp = self.ops.len();
                let jump = self.last_jmp;
                self.next_token()?;
                self.add()?;
                self.cmp_chain(next)?;
                self.set_jump(jump);
            }
            None => self.add_func(Func::Binary(func)),
        }
        Some(())
    }

    fn cmp(&mut self) -> Option<()> {
        self.add()?;
        if let Some(func) = self.cmp_func() {
            self.next_token()?;
            self.add()?;
            self.cmp_chain(func)?;
        }
        Some(())
    }

    fn not(&mut self) -> Option<()> {
        if self.token == Token::Not {
            self.next_token()?;
            self.not()?;
            self.add_func(Func::Unary(op_not));
            return Some(());
        }
        self.cmp()
    }

    fn and(&mut self) -> Option<()> {
        self.not()?;
        if self.token == Token::And {
            let jump = self.add_jump(Op::JmpAnd(0));
            self.next_token()?;
            self.and()?;
            self.set_jump(jump);
        }
        Some(())
    }

    fn or(&mut self) -> Option<()> {
        self.and()?;
        if self.token == Token::Or {
            let jump = self.add_jump(Op::JmpOr(0));
            self.next_token()?;
            self.or()?;
            self.set_jump(jump);
        }
        Some(())
    }

    fn expr(&mut self) -> Option<()> {
        // Nothing before this point may be folded into, unless no jump happens at all.
        let prev_last_jmp = self.last_jmp;
        let start = self.ops.len();
        self.last_jmp = start;
        self.or()?;
        if self.token == Token::If {
            // `body if condition else other`: the body runs after the condition, so it is set
            // aside and put back behind it.
            let body = self.ops.split_off(start.min(self.ops.len()));
            self.last_jmp = start;
            self.stack = self.stack.saturating_sub(1);
            self.next_token()?;
            self.or()?;
            if self.token != Token::Else {
                return None;
            }
            self.next_token()?;
            let jmp_else = self.add_jump(Op::JmpElse(0));
            self.ops.extend(body);
            self.stack += 1;
            let jmp_end = self.add_jump(Op::Jmp(0));
            self.set_jump(jmp_else);
            self.expr()?;
            self.set_jump(jmp_end);
        } else if self.last_jmp == start {
            // No jump happened: what was foldable before still is.
            self.last_jmp = prev_last_jmp;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // After source/blender/blenlib/tests/BLI_expr_pylike_eval_test.cc.

    fn parse_fail(s: &str) {
        assert!(!Expression::parse(s, &[]).is_valid(), "{s} should not parse");
    }

    fn constant(s: &str, want: f64) {
        let e = Expression::parse(s, &[]);
        assert!(e.is_valid() && e.is_constant(), "{s}: {e:?}");
        assert_eq!(e.eval(&[]), Ok(want), "{s}");
    }

    fn not_constant(s: &str, want: f64) {
        let e = Expression::parse(s, &[]);
        assert!(e.is_valid() && !e.is_constant(), "{s}: {e:?}");
        assert_eq!(e.eval(&[]), Ok(want), "{s}");
    }

    fn with_x(s: &str, x: f64, want: f64) {
        assert_eq!(Expression::parse(s, &["x"]).eval(&[x]), Ok(want), "{s} at {x}");
    }

    fn error(s: &str, x: f64, want: EvalError) {
        assert_eq!(Expression::parse(s, &["x"]).eval(&[x]).map_err(|e| e.0), Err(want), "{s} at {x}");
    }

    #[test]
    fn syntax_errors() {
        for s in [
            "",
            "01",
            "1.2.3",
            "1e",
            "1e-",
            "(",
            "1+",
            "1 2",
            "x",
            "a+b",
            "sin",
            "sin()",
            "sin(1,2)",
            "sin(1",
            "1 if",
            "1 if 0",
            "1 if 0 else",
            "1 < ",
            "$",
            "a ** 2",
            "1 // 2",
            "[1]",
            "atan2(1)",
            "clamp(1,2)",
            "min()",
            "é",
        ] {
            parse_fail(s);
        }
    }

    #[test]
    fn constants_fold() {
        for (s, v) in [
            ("0", 0.0),
            ("00", 0.0),
            ("1.5", 1.5),
            (".5", 0.5),
            ("1.", 1.0),
            ("2.e1", 20.0),
            ("1e-2", 0.01),
            ("True", 1.0),
            ("False", 0.0),
            ("- -1", 1.0),
            ("+1", 1.0),
            ("1 + 2 * 3", 7.0),
            ("(1 + 2) * 3", 9.0),
            ("10 / 4", 2.5),
            ("2 - 3 - 4", -5.0),
            ("not 1", 0.0),
            ("not 0", 1.0),
            ("1 < 2", 1.0),
            ("2 <= 1", 0.0),
            ("1 != 1", 0.0),
            ("abs(-2)", 2.0),
            ("int(-1.9)", -1.0),
            ("round(2.5)", 3.0),
            ("clamp(2)", 1.0),
            ("clamp(5, 1, 3)", 3.0),
            ("lerp(2, 4, 0.5)", 3.0),
            ("smoothstep(0, 1, 0.5)", 0.5),
            ("pow(2, 3)", 8.0),
            ("fmod(7, 4)", 3.0),
            ("degrees(pi)", 180.0),
            ("log(8, 2)", 8.0f64.ln() / 2.0f64.ln()),
        ] {
            constant(s, v);
        }
    }

    #[test]
    fn jumps() {
        for (s, v) in [
            ("min(1,2,3)", 1.0),
            ("max(1,2,3)", 3.0),
            ("min(3,2,1)", 1.0),
            ("1 < 2 < 3", 1.0),
            ("1 < 4 < 3", 0.0),
            ("1 and 2", 2.0),
            ("0 and 2", 0.0),
            ("1 or 2", 1.0),
            ("0 or 2", 2.0),
            ("1 if 1 else 2", 1.0),
            ("1 if 0 else 2", 2.0),
            ("1 if 0 else 2 if 0 else 3", 3.0),
            ("1 + (2 if 1 else 3) * 2", 5.0),
            ("not (1 or 0) or 5", 5.0),
        ] {
            not_constant(s, v);
        }
    }

    #[test]
    fn parameters() {
        with_x("x + 1", 2.0, 3.0);
        with_x("x * x - 2", 3.0, 7.0);
        with_x("1 if x > 2 else -1", 3.0, 1.0);
        with_x("1 if x > 2 else -1", 2.0, -1.0);
        with_x("0 < x <= 1", 1.0, 1.0);
        with_x("0 < x <= 1", 1.5, 0.0);
        // The last of two equal names.
        assert_eq!(Expression::parse("x", &["x", "x"]).eval(&[1.0, 2.0]), Ok(2.0));
        let e = Expression::parse("frame * 2", &["frame", "var"]);
        assert!(e.is_using_param(0) && !e.is_using_param(1));
        // Fewer values than names is a bug in the caller.
        assert_eq!(e.eval(&[]).map_err(|e| e.0), Err(EvalError::Fatal));
        assert_eq!(Expression::default().eval(&[]).map_err(|e| e.0), Err(EvalError::Invalid));
    }

    #[test]
    fn math_errors() {
        error("1 / x", 0.0, EvalError::DivByZero);
        error("x / 0", 1.0, EvalError::DivByZero);
        error("x / 0", 0.0, EvalError::Math);
        error("sqrt(x)", -1.0, EvalError::Math);
        error("log(x)", 0.0, EvalError::DivByZero);
        error("log(x)", -1.0, EvalError::Math);
        error("log(x, 1)", 2.0, EvalError::DivByZero);
        error("pow(x, -1)", 0.0, EvalError::DivByZero);
        error("pow(x, 0.5)", -1.0, EvalError::Math);
        error("fmod(x, 0)", 1.0, EvalError::Math);
        error("asin(x)", 2.0, EvalError::Math);
        error("smoothstep(x, x, 1)", 1.0, EvalError::Math);
        // Folding stops where an operation raises something.
        assert!(!Expression::parse("1 / 0", &[]).is_constant());
    }
}
