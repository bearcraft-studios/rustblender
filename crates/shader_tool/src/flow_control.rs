// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/flow_control.cc (v5.3.1).

//! Loop unrolling and static branches, of the legacy compiler.

use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor, leading_number};
use crate::scope::Scope;
use crate::token::Token;

/// `std::stol`: spaces, a sign, then the digits.
fn stol(str_: &str) -> i64 {
    let str_ = str_.trim_start();
    match str_.strip_prefix('-') {
        Some(digits) => -leading_number(digits),
        None => leading_number(str_.strip_prefix('+').unwrap_or(str_)),
    }
}

/// The parts of `for (init; condition; iter)`; an absent one is invalid.
struct LoopArgs<'a> {
    init: Scope<'a>,
    condition: Scope<'a>,
    iter: Scope<'a>,
}

/// How often a loop is unrolled and with which values of its counter.
struct Iterations {
    count: i32,
    init: i64,
    incr: i64,
    condition_is_trivial: bool,
    iteration_is_trivial: bool,
}

impl SourceProcessor {
    fn parse_for_args<'a>(&self, loop_args: Scope<'a>) -> LoopArgs<'a> {
        let invalid = Scope::invalid(loop_args.parser);
        let mut result = LoopArgs { init: invalid, condition: invalid, iter: invalid };
        loop_args.foreach_scope(ScopeType::LoopArg, |arg| {
            let (before, after) = (arg.front().prev(), arg.back().next());
            if before == '(' && after == ';' {
                result.init = arg;
            } else if before == ';' && after == ';' {
                result.condition = arg;
            } else if before == ';' && after == ')' {
                result.iter = arg;
            } else {
                self.report_error(arg.front(), "Invalid loop declaration.");
            }
        });
        result
    }

    /// If possible, replaces the index of the loop iteration inside the given string.
    fn replace_loop_index(&self, str_: &str, index_name: &str, loop_index: i64) -> Result<String, ParserException> {
        let mut str_parser = self.new_parser()?;
        str_parser.set_str(str_)?;
        str_parser.global_scope().foreach_token(TokenType::Word, |tok| {
            if tok.str() == index_name {
                // An `int` in the original.
                str_parser.replace_keep_whitespace(tok, &(loop_index as i32).to_string());
            }
        });
        Ok(str_parser.result_get().to_owned())
    }

    /// The original's `process_loop`.
    // Its `body_prefix` and `body_suffix` are never given: left out.
    fn unroll_loop(
        &self,
        parser: &Parser<'_>,
        loop_start: Token<'_>,
        iterations: &Iterations,
        args: &LoopArgs<'_>,
        body: Scope<'_>,
    ) -> Result<(), ParserException> {
        let LoopArgs { init, condition: cond, iter } = args;

        // Check that there is no unsupported keywords in the loop body.
        let mut error = false;
        // Checks if `continue` exists, even in switch statement inside the unrolled loop.
        body.foreach_token(TokenType::Continue, |token| {
            if token.scope().first_scope_of_type(ScopeType::LoopBody) == body {
                self.report_error(token, "Unrolled loop cannot contain \"continue\" statement.");
                error = true;
            }
        });
        // Checks if `break` exists directly the unrolled loop scope. Switch statements are ok.
        body.foreach_token(TokenType::Break, |token| {
            if token.scope().first_scope_of_type(ScopeType::LoopBody) == body {
                let switch_scope = token.scope().first_scope_of_type(ScopeType::SwitchBody);
                if switch_scope.is_invalid() || !body.contains(switch_scope) {
                    self.report_error(token, "Unrolled loop cannot contain \"break\" statement.");
                    error = true;
                }
            }
        });
        if error {
            return Ok(());
        }

        if !parser.replace_try_keep_whitespace((loop_start, body.back()), "") {
            // This is the case of nested loops. This loop will be processed in another parser pass.
            return Ok(());
        }

        let indent = |scope: &Scope<'_>, less: usize| {
            if scope.is_valid() { " ".repeat(scope.front().char_number().saturating_sub(less)) } else { String::new() }
        };
        let indent_init = indent(init, 1);
        let indent_cond = indent(cond, 3);
        let indent_iter = indent(iter, 0);
        let indent_body = indent(&body, 0);
        let indent_end = " ".repeat(body.back().char_number());
        let end = body.back();

        parser.insert_after(end, "\n");
        if init.is_valid() && !iterations.iteration_is_trivial {
            parser.insert_line_number(end, init.front().line_number(), "");
            parser.insert_after(end, &format!("{indent_init}{{{};\n", init.str_with_whitespace()));
        } else {
            parser.insert_after(end, "{\n");
        }
        let mut value = iterations.init;
        for _ in 0..iterations.count {
            if cond.is_valid() && !iterations.condition_is_trivial {
                parser.insert_line_number(end, cond.front().line_number(), "");
                parser.insert_after(end, &format!("{indent_cond}if({})\n", cond.str_with_whitespace()));
            }
            parser.insert_line_number(end, body.front().line_number(), "");
            let body_str = body.str_with_whitespace();
            let body_str = if iter.is_invalid() || !iterations.iteration_is_trivial || body_str.is_empty() {
                body_str.to_owned()
            } else {
                self.replace_loop_index(body_str, iter.get(0).str(), value)?
            };
            parser.insert_after(end, &format!("{indent_body}{body_str}\n"));
            if iter.is_valid() && !iterations.iteration_is_trivial {
                parser.insert_line_number(end, iter.front().line_number(), "");
                parser.insert_after(end, &format!("{indent_iter}{};\n", iter.str_with_whitespace()));
            }
            value += iterations.incr;
        }
        parser.insert_line_number(end, end.line_number(), "");
        parser.insert_after(end, &format!("{indent_end}{}", end.str_with_whitespace()));
        Ok(())
    }

    /// `[[unroll]]`: how often a loop over integer literals runs. None after a report.
    fn loop_iterations(&self, parser: &Parser<'_>, for_tok: Token<'_>, args: &LoopArgs<'_>) -> Option<Iterations> {
        let LoopArgs { init, condition: cond, iter } = args;
        let fail = |tok: Token<'_>, message: &str| {
            self.report_error(tok, message);
            None
        };

        // Init statement.
        let (var_type, var_name, var_init) = (init.get(0), init.get(1), init.get(2));
        if var_type.str() != "int" && var_type.str() != "uint" {
            return fail(var_init, "Can only unroll integer based loop.");
        }
        if var_init != '=' {
            return fail(var_init, "Expecting assignment here.");
        }
        if init.get(3) != TokenType::Number && init.get(3) != '-' {
            return fail(init.get(3), "Expecting integer literal here.");
        }

        // Conditional statement.
        let (cond_var, cond_type) = (cond.get(0), cond.get(1));
        let has_sign = cond.get(2) == '+' || cond.get(2) == '-';
        let cond_end = cond.get(if has_sign { 3 } else { 2 });
        if cond_var.str() != var_name.str() {
            return fail(cond_var, "Non matching loop counter variable.");
        }
        if cond_end != TokenType::Number {
            return fail(cond_end, "Expecting integer literal here.");
        }

        // Iteration statement.
        let (iter_var, iter_type) = (iter.get(0), iter.get(1));
        if iter_var.str() != var_name.str() {
            return fail(iter_var, "Non matching loop counter variable.");
        }
        let (incr, unsupported) = if iter_type == TokenType::Increment {
            (1, [TokenType::GThan, TokenType::GEqual])
        } else if iter_type == TokenType::Decrement {
            (-1, [TokenType::LThan, TokenType::LEqual])
        } else {
            return fail(iter_type, "Unsupported loop expression. Expecting ++ or --.");
        };
        if unsupported.iter().any(|type_| cond_type == *type_) {
            return fail(for_tok, "Unsupported condition in unrolled loop.");
        }

        let init_value = stol(&parser.substr_range_inclusive(var_init.next(), var_init.scope().back()));
        // Two or three tokens: the sign, if there is one, and the number.
        let end_value = stol(&parser.substr_range_inclusive(cond.get(2), cond_end));
        // TODO(fclem): Support arbitrary strides (aka, arbitrary iter statement).
        let mut count = (end_value - init_value).abs() as i32;
        if cond_type == TokenType::GEqual || cond_type == TokenType::LEqual {
            count += 1;
        }
        Some(Iterations {
            count,
            init: init_value,
            incr,
            condition_is_trivial: cond_end == cond.back(),
            iteration_is_trivial: iter_type == iter.back(),
        })
    }

    /// `lower_loop_unroll`.
    pub(crate) fn lower_loop_unroll(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        loop {
            {
                let parser = &*parser;
                let root = parser.global_scope();
                // WORKAROUND: We need to differentiate for and switch statements apart for proper break and
                // continue statement usage linting. For this, we modify the body scope types to be able to
                // detect which loop or switch body the break and continue statements are part of.
                root.foreach_match("f(..)[[..]]{..}", |tokens| tokens[11].scope().set_type(ScopeType::LoopBody));
                root.foreach_match("f(..){..}", |tokens| tokens[5].scope().set_type(ScopeType::LoopBody));
                root.foreach_match("h(..){..}", |tokens| tokens[5].scope().set_type(ScopeType::SwitchBody));

                let mut result = Ok(());

                // [[unroll]].
                root.foreach_match("f(..)[[A]]{..}", |tokens| {
                    if result.is_err() || tokens[6].scope().str_with_whitespace() != "[unroll]" {
                        return;
                    }
                    let args = self.parse_for_args(tokens[1].scope());
                    if let Some(iterations) = self.loop_iterations(parser, tokens[0], &args) {
                        result = self.unroll_loop(parser, tokens[0], &iterations, &args, tokens[10].scope());
                    }
                });

                // [[unroll_n(n)]].
                root.foreach_match("f(..)[[A(1)]]{..}", |tokens| {
                    if result.is_err() || tokens[7].str() != "unroll_n" {
                        return;
                    }
                    let args = self.parse_for_args(tokens[1].scope());
                    let iterations = Iterations {
                        count: stol(tokens[9].str()) as i32,
                        init: 0,
                        incr: 0,
                        condition_is_trivial: false,
                        iteration_is_trivial: false,
                    };
                    result = self.unroll_loop(parser, tokens[0], &iterations, &args, tokens[13].scope());
                });
                result?;
            }
            if !parser.apply_mutations()? {
                break;
            }
        }

        // Check for remaining keywords.
        parser.global_scope().foreach_match("[[A", |tokens| {
            if tokens[2].str().contains("unroll") {
                self.report_error(tokens[0], "Incompatible loop format for [[unroll]].");
            }
        });
        Ok(())
    }

    /// `lower_static_branch`.
    pub(crate) fn lower_static_branch(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        loop {
            // Transform `if constexpr (...)` into `if (...) [[static_branch]]`.
            parser.global_scope().foreach_match("iC(..)", |tokens| {
                parser.erase(tokens[1]);
                parser.insert_after(tokens[5], "[[static_branch]]");
            });
            if !parser.apply_mutations()? {
                break;
            }
        }

        loop {
            parser.global_scope().foreach_match("i(..)[[A]]{..}", |tokens| {
                if tokens[7].str() == "static_branch" {
                    self.lower_one_static_branch(parser, tokens[0], tokens[1].scope(), tokens[10].scope());
                }
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `if (condition) [[static_branch]] {body}` becomes `#if`.
    fn lower_one_static_branch(&self, parser: &Parser<'_>, if_tok: Token<'_>, condition: Scope<'_>, body: Scope<'_>) {
        let mut body = body;

        if condition.str().contains("&&") || condition.str().contains("||") {
            self.report_error(condition.get(0), "Expecting single condition.");
            return;
        }

        let negated = condition.get(1).str() == "!";
        let i = if negated { 2 } else { 1 };
        // TODO(fclem): Make full check of all params.
        let is_constexpr = condition.get(i).str() == "true" || condition.get(i).str() == "false";
        let constexpr_val = is_constexpr && ((condition.get(i).str() == "true") ^ negated);

        if condition.get(i).str() != "srt_access" && !is_constexpr {
            self.report_error(
                if_tok,
                "Expecting compilation or specialization constant. Make sure SRT arguments have the \
                 [[resource_table]] attribute.",
            );
            return;
        }

        let before_body = body.front().prev();

        let mut test = if is_constexpr {
            (if constexpr_val { "1" } else { "0" }).to_owned()
        } else {
            format!("{}SRT_CONSTANT_{} ", if negated { "!" } else { "" }, condition.get(4 + i).str())
        };
        let rest = condition.get(if is_constexpr { 2 } else { 7 });
        if rest != condition.back().prev() {
            test += &parser.substr_range_inclusive(rest, condition.back().prev());
        }
        let directive = if if_tok.prev() == TokenType::Else { "#elif " } else { "#if " };

        parser.insert_directive(before_body, &format!("{directive}{test}"));
        parser.erase((if_tok, before_body));

        if body.back().next() == TokenType::Else {
            let else_tok = body.back().next();
            parser.erase(else_tok);
            if else_tok.next() == TokenType::If {
                // Will be processed later.
                let next_if = else_tok.next();
                // Ensure the rest of the if clauses also have the attribute.
                let attributes = next_if.next().scope().back().next().scope();
                if attributes.type_() != ScopeType::Subscript
                    || attributes.front().next().scope().str_exclusive() != "static_branch"
                {
                    self.report_error(next_if, "Expecting next if statement to also be a static branch.");
                }
                return;
            }
            body = else_tok.next().scope();

            parser.insert_directive(else_tok, "#else");
        }
        parser.insert_directive(body.back(), "#endif");
    }
}
