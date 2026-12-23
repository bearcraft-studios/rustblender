// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/expression.hh (v5.3.1).

//! Simple integer logic expression using a Pratt-parser.
//!
//! `ExpressionLexer` is `LexerFn::ExpressionLexer` (`token_stream.rs`).

use std::ops::{Deref, DerefMut};

use crate::lexit::TokenType;
use crate::pratt_parser::{BindingPower, ErrorType, PrattParser};
use crate::token::{Token, to_str};
use crate::token_stream::{LexerFn, Parser, ParserFn};

/// Simple expression parsing and evaluation.
/// Will evaluate starting the given token until the end of the token stream.
/// As this is supposed to be use for preprocessor directives, unknown identifiers (words) will
/// evaluate to 0.
#[derive(Clone, Debug)]
pub struct ExpressionParser {
    pub parser: Parser,
}

impl Deref for ExpressionParser {
    type Target = Parser;
    fn deref(&self) -> &Parser {
        &self.parser
    }
}

impl DerefMut for ExpressionParser {
    fn deref_mut(&mut self) -> &mut Parser {
        &mut self.parser
    }
}

impl Default for ExpressionParser {
    fn default() -> Self {
        ExpressionParser::new()
    }
}

impl ExpressionParser {
    pub fn new() -> Self {
        ExpressionParser { parser: Parser::new(LexerFn::ExpressionLexer, ParserFn::NullParser) }
    }

    /// The value of the text given to `lexical_analysis`. The error is the text of the original's exception.
    pub fn eval(&self) -> Result<i64, String> {
        debug_assert!(self.parser.size() > 0);
        let mut ctx = EvalContext { tok: self.parser.get(0) };

        let v = ctx.expr(BindingPower(0))?;
        if ctx.peek() != TokenType::Invalid {
            return Err("Trailing input".to_string());
        }
        Ok(v)
    }
}

/// `std::stoull(text, nullptr, 0)` for a number token, which has no sign: hexadecimal after `0x`, octal after `0`,
/// and what follows the digits is ignored. `None` if it doesn't fit.
fn stoull(text: &str) -> Option<u64> {
    let (digits, radix) = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) if hex.starts_with(|c: char| c.is_ascii_hexdigit()) => (hex, 16),
        _ if text.starts_with('0') => (text, 8),
        _ => (text, 10),
    };
    let count = digits.bytes().take_while(|c| char::from(*c).is_digit(radix)).count();
    u64::from_str_radix(digits.get(..count)?, radix).ok()
}

/// Overflow is undefined in the original; here it wraps around, and a shift takes the low 6 bits of its count.
struct EvalContext<'a> {
    tok: Token<'a>,
}

impl<'a> PrattParser for EvalContext<'a> {
    type Output = i64;
    type Node = Token<'a>;
    type Error = String;

    fn identifier(&mut self, _t: Token<'a>) -> Result<i64, String> {
        // Undefined identifier (not macro substituted). Evaluate to 0.
        Ok(0)
    }

    fn number_literal(&mut self, t: Token<'a>) -> Result<i64, String> {
        stoull(t.str()).map(|v| v as i64).ok_or_else(|| "stoull argument out of range".to_string())
    }

    fn string_literal(&mut self, _t: Token<'a>) -> Result<i64, String> {
        Err("Invalid expression: strings not supported".to_string())
    }

    fn prefix(&mut self, t: Token<'a>, p: BindingPower) -> Result<i64, String> {
        match t.type_() {
            TokenType::Plus => self.expr(p),
            TokenType::Minus => Ok(self.expr(p)?.wrapping_neg()),
            TokenType::Not => {
                let v = self.expr(p)?;
                // Note that '!' token is of MultiTok class and can contain many unary '!'.
                let odd = t.str().len() & 1 != 0;
                Ok(i64::from(if odd { v == 0 } else { v != 0 }))
            }
            TokenType::BitwiseNot => Ok(!self.expr(p)?),
            _ => Err("Invalid prefix operator".to_string()),
        }
    }

    fn parenthesis(&mut self, _t: Token<'a>, p: BindingPower) -> Result<i64, String> {
        // Parse the whole parenthesis expression.
        let v = self.expr(p)?;
        // Consume the closing parenthesis.
        if self.consume().type_() != TokenType::ParClose {
            return Err("Expected ')'".to_string());
        }
        Ok(v)
    }

    fn member(&mut self, _left: i64, _t: Token<'a>) -> Result<i64, String> {
        Err("Invalid operator: member access not supported".to_string())
    }

    fn function_call(&mut self, _left: i64, _t: Token<'a>) -> Result<i64, String> {
        Err("Invalid expression: function call not supported".to_string())
    }

    fn subscript(&mut self, _left: i64, _t: Token<'a>) -> Result<i64, String> {
        Err("Invalid operator: subscript not supported".to_string())
    }

    fn suffix(&mut self, _left: i64, _t: Token<'a>) -> Result<i64, String> {
        Err("Invalid operator: suffix not supported".to_string())
    }

    fn comma(&mut self, _left: i64, _t: Token<'a>, _p: BindingPower) -> Result<i64, String> {
        Err("Invalid operator: comma not supported".to_string())
    }

    fn binary(&mut self, left: i64, t: Token<'a>, p: BindingPower) -> Result<i64, String> {
        match t.type_() {
            TokenType::Multiply => Ok(left.wrapping_mul(self.expr(p)?)),
            TokenType::Divide => match self.expr(p)? {
                0 => Err("Division by zero".to_string()),
                right => Ok(left.wrapping_div(right)),
            },
            TokenType::Modulo => match self.expr(p)? {
                0 => Err("Modulo by zero".to_string()),
                right => Ok(left.wrapping_rem(right)),
            },
            TokenType::Plus => Ok(left.wrapping_add(self.expr(p)?)),
            TokenType::Minus => Ok(left.wrapping_sub(self.expr(p)?)),
            TokenType::LShift => Ok(left.wrapping_shl(self.expr(p)? as u32)),
            TokenType::RShift => Ok(left.wrapping_shr(self.expr(p)? as u32)),
            TokenType::LThan => Ok(i64::from(left < self.expr(p)?)),
            TokenType::LEqual => Ok(i64::from(left <= self.expr(p)?)),
            TokenType::GThan => Ok(i64::from(left > self.expr(p)?)),
            TokenType::GEqual => Ok(i64::from(left >= self.expr(p)?)),
            TokenType::Equal => Ok(i64::from(left == self.expr(p)?)),
            TokenType::NotEqual => Ok(i64::from(left != self.expr(p)?)),
            TokenType::And => Ok(left & self.expr(p)?),
            TokenType::Xor => Ok(left ^ self.expr(p)?),
            TokenType::Or => Ok(left | self.expr(p)?),
            TokenType::LogicalAnd => {
                // Avoid short circuit.
                let right = self.expr(p)?;
                Ok(i64::from(left != 0 && right != 0))
            }
            TokenType::LogicalOr => {
                // Avoid short circuit.
                let right = self.expr(p)?;
                Ok(i64::from(left != 0 || right != 0))
            }
            _ => Err("Invalid operator".to_string()),
        }
    }

    fn ternary(
        &mut self,
        left: i64,
        _t: Token<'a>,
        p_first: BindingPower,
        p_second: BindingPower,
    ) -> Result<i64, String> {
        let tval = self.expr(p_first)?;
        if self.consume().type_() != TokenType::Colon {
            self.error(ErrorType::ExpectedColon, TokenType::Colon)?;
        }
        let fval = self.expr(p_second)?;
        Ok(if left != 0 { tval } else { fval })
    }

    fn error(&mut self, err: ErrorType, type_: TokenType) -> Result<i64, String> {
        Err(match err {
            ErrorType::ExpectedParenthesis => "Expected ')'".to_string(),
            ErrorType::ExpectedColon => "Expected ':'".to_string(),
            ErrorType::InvalidOperator => format!("Invalid operator {}", to_str(type_)),
            ErrorType::InvalidExpression => "Invalid expression".to_string(),
        })
    }

    fn peek(&self) -> TokenType {
        self.tok.type_()
    }

    fn consume(&mut self) -> Token<'a> {
        let t = self.tok;
        self.tok = self.tok.next();
        t
    }

    fn to_type(&self, t: Token<'a>) -> TokenType {
        t.type_()
    }
}
