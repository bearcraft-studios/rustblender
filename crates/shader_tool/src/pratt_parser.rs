// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/pratt_parser.hh (v5.3.1).

//! `PrattParser`: expressions with C's operator precedence, whatever they are evaluated to (a number, a type, the
//! code to write).

use crate::lexit::TokenType;

/// `PrattParser::ErrorType`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorType {
    ExpectedParenthesis,
    ExpectedColon,
    InvalidOperator,
    InvalidExpression,
}

/// `PrattParser::BindingPower`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct BindingPower(pub i32);

impl BindingPower {
    /// Unary operators must have the highest precedence.
    pub const PREFIX: BindingPower = BindingPower(120);
    /// Let parenthesis evaluate everything until a closing parenthesis.
    pub const PARENTHESIS: BindingPower = BindingPower(0);
}

/// Base of the Pratt parsers: the last four methods are given, the others are what a parser implements.
///
/// Every method that evaluates gives a `Result`, whose error ends the whole expression, as an exception does in the
/// original. A parser that notes its errors and goes on uses `Infallible` as its `Error`.
pub trait PrattParser {
    /// `ResultT`: what an expression evaluates to.
    type Output;
    /// `NodeT`: a token, or a node that stands as one.
    type Node: Copy;
    type Error;

    fn identifier(&mut self, t: Self::Node) -> Result<Self::Output, Self::Error>;
    fn number_literal(&mut self, t: Self::Node) -> Result<Self::Output, Self::Error>;
    fn string_literal(&mut self, t: Self::Node) -> Result<Self::Output, Self::Error>;
    fn prefix(&mut self, t: Self::Node, p: BindingPower) -> Result<Self::Output, Self::Error>;
    /// Must parse closing token.
    fn parenthesis(&mut self, t: Self::Node, p: BindingPower) -> Result<Self::Output, Self::Error>;
    fn member(&mut self, left: Self::Output, t: Self::Node) -> Result<Self::Output, Self::Error>;
    /// Must parse closing token.
    fn function_call(&mut self, left: Self::Output, t: Self::Node) -> Result<Self::Output, Self::Error>;
    /// Must parse closing token.
    fn subscript(&mut self, left: Self::Output, t: Self::Node) -> Result<Self::Output, Self::Error>;
    fn suffix(&mut self, left: Self::Output, t: Self::Node) -> Result<Self::Output, Self::Error>;
    fn comma(&mut self, left: Self::Output, t: Self::Node, p: BindingPower) -> Result<Self::Output, Self::Error>;
    fn binary(&mut self, left: Self::Output, t: Self::Node, p: BindingPower) -> Result<Self::Output, Self::Error>;
    /// Must parse the colon.
    fn ternary(
        &mut self,
        left: Self::Output,
        t: Self::Node,
        p_first: BindingPower,
        p_second: BindingPower,
    ) -> Result<Self::Output, Self::Error>;
    fn error(&mut self, err: ErrorType, type_: TokenType) -> Result<Self::Output, Self::Error>;
    /// The type of the next token, `Invalid` at the end.
    fn peek(&self) -> TokenType;
    fn consume(&mut self) -> Self::Node;
    fn to_type(&self, t: Self::Node) -> TokenType;

    fn expr(&mut self, right: BindingPower) -> Result<Self::Output, Self::Error> {
        // Parse unary operator, evaluate parenthesis, evaluate constant.
        let t = self.consume();
        let mut left = self.nud(t)?;

        // While left binding power is greater than the right, continue consuming binary operations.
        while self.peek() != TokenType::Invalid && self.left_binding_power(self.peek())? > right.0 {
            let t = self.consume();
            left = self.led(left, t)?;
        }

        Ok(left)
    }

    /// How a token evaluates without left context (e.g. unary operator).
    /// Also known as Null-Denotation or NUD.
    fn nud(&mut self, t: Self::Node) -> Result<Self::Output, Self::Error> {
        let type_ = self.to_type(t);

        match type_ {
            TokenType::Word => self.identifier(t),
            TokenType::Number => self.number_literal(t),
            TokenType::String => self.string_literal(t),
            // Note that '!' token is of MultiTok class and can contain many unary '!'.
            // Implementation must take care of it.
            TokenType::Increment
            | TokenType::Decrement
            | TokenType::Plus
            | TokenType::Minus
            | TokenType::Not
            | TokenType::BitwiseNot => self.prefix(t, BindingPower::PREFIX),
            // Parse the whole parenthesis expression.
            TokenType::ParOpen => self.parenthesis(t, BindingPower::PARENTHESIS),
            _ => self.error(ErrorType::InvalidExpression, type_),
        }
    }

    /// How a token evaluates from left-to-right, on two operands.
    /// Also known as Left-Denotation or LED.
    fn led(&mut self, left: Self::Output, t: Self::Node) -> Result<Self::Output, Self::Error> {
        let type_ = self.to_type(t);

        match type_ {
            TokenType::Dot => self.member(left, t),
            TokenType::SquareOpen => self.subscript(left, t),
            TokenType::ParOpen => self.function_call(left, t),
            TokenType::Increment | TokenType::Decrement => self.suffix(left, t),
            TokenType::Multiply
            | TokenType::Divide
            | TokenType::Modulo
            | TokenType::Plus
            | TokenType::Minus
            | TokenType::LShift
            | TokenType::RShift
            | TokenType::LThan
            | TokenType::LEqual
            | TokenType::GThan
            | TokenType::GEqual
            | TokenType::Equal
            | TokenType::NotEqual
            | TokenType::And
            | TokenType::Xor
            | TokenType::Or
            | TokenType::LogicalAnd
            | TokenType::LogicalOr => {
                let power = self.left_binding_power(type_)?;
                self.binary(left, t, BindingPower(power))
            }
            TokenType::Comma => {
                let power = self.left_binding_power(type_)?;
                self.comma(left, t, BindingPower(power))
            }
            TokenType::Assign
            | TokenType::AssignAdd
            | TokenType::AssignSub
            | TokenType::AssignMul
            | TokenType::AssignDiv
            | TokenType::AssignLShift
            | TokenType::AssignRShift => {
                // Subtract 1 to enforce Right-Associativity
                let power = self.left_binding_power(type_)? - 1;
                self.binary(left, t, BindingPower(power))
            }
            TokenType::Question => {
                // The middle expression can be almost anything so use 0 so it only stops at the ':' (since
                // Colon has a precedence of 0).
                // Second expression uses (Question - 1) to handle right-associativity.
                let power = self.left_binding_power(TokenType::Question)? - 1;
                self.ternary(left, t, BindingPower(0), BindingPower(power))
            }
            _ => self.error(ErrorType::InvalidOperator, type_),
        }
    }

    /// C/C++ binding power.
    fn left_binding_power(&mut self, type_: TokenType) -> Result<i32, Self::Error> {
        let power = match type_ {
            TokenType::Increment | TokenType::Decrement | TokenType::SquareOpen | TokenType::Dot => 130,
            TokenType::Multiply | TokenType::Divide | TokenType::Modulo => 110,
            TokenType::Plus | TokenType::Minus => 100,
            TokenType::LShift | TokenType::RShift => 90,
            TokenType::LThan | TokenType::LEqual | TokenType::GThan | TokenType::GEqual => 80,
            TokenType::Equal | TokenType::NotEqual => 70,
            TokenType::And => 60,
            TokenType::Xor => 50,
            TokenType::Or => 40,
            TokenType::LogicalAnd => 30,
            TokenType::LogicalOr => 20,
            TokenType::Question => 10,
            TokenType::Assign
            | TokenType::AssignAdd
            | TokenType::AssignSub
            | TokenType::AssignMul
            | TokenType::AssignDiv
            | TokenType::AssignLShift
            | TokenType::AssignRShift => 5,
            TokenType::Comma => 2,
            TokenType::Colon | TokenType::ParOpen | TokenType::ParClose => 0,
            // Prefix operators don't bind to the left!
            TokenType::Not | TokenType::BitwiseNot => 0,
            // EndOfFile
            TokenType::Invalid => -1,
            _ => {
                self.error(ErrorType::InvalidOperator, type_)?;
                -1
            }
        };
        Ok(power)
    }
}
