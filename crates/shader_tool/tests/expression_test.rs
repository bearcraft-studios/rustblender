// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Apache-2.0
//
// Ported from source/blender/gpu/shader_tool/tests/expression_test.cc (v5.3.1).

use shader_tool::expression::ExpressionParser;

fn eval(str_: &str) -> Result<i64, String> {
    let mut parser = ExpressionParser::new();
    parser.lexical_analysis(str_);
    parser.eval()
}

fn test_expression(str_: &str) -> i64 {
    eval(str_).unwrap_or_else(|err| {
        eprintln!("Error: {err}");
        9999999
    })
}

#[test]
fn expression_parser() {
    // --- Basic arithmetic ---
    assert_eq!(test_expression("1+2+3"), 6);
    assert_eq!(test_expression("1*2+3"), 5);
    assert_eq!(test_expression("1+2*3"), 7);
    assert_eq!(test_expression("10-3-2"), 5);
    assert_eq!(test_expression("10-(3-2)"), 9);
    assert_eq!(test_expression("20/5/2"), 2);

    // --- Parenthesis ---
    assert_eq!(test_expression("(1+2)*3"), 9);
    assert_eq!(test_expression("((2+3)*4)"), 20);

    // --- Unary operators ---
    assert_eq!(test_expression("-1+2"), 1);
    assert_eq!(test_expression("~0"), !0);
    assert_eq!(test_expression("!0"), 1);
    assert_eq!(test_expression("!5"), 0);

    // --- Bitwise operators ---
    assert_eq!(test_expression("1|2"), 3);
    assert_eq!(test_expression("3&1"), 1);
    assert_eq!(test_expression("1^3"), 2);
    // Not supported yet.
    assert_eq!(test_expression("1 << 3"), 8);
    assert_eq!(test_expression("8 >> 2"), 2);

    // --- Bitwise vs arithmetic precedence ---
    // Not supported yet.
    assert_eq!(test_expression("1 + 2 << 2"), 12); // (1+2)<<2
    assert_eq!(test_expression("1 << 2 + 1"), 8); // 1<<(2+1)

    // --- Comparison operators ---
    assert_eq!(test_expression("1 < 2"), 1);
    assert_eq!(test_expression("2 <= 2"), 1);
    assert_eq!(test_expression("3 > 5"), 0);
    assert_eq!(test_expression("3 != 4"), 1);
    assert_eq!(test_expression("3 == 3"), 1);

    // --- Logical operators ---
    assert_eq!(test_expression("1 && 1"), 1);
    assert_eq!(test_expression("1 && 0"), 0);
    assert_eq!(test_expression("0 || 1"), 1);
    assert_eq!(test_expression("0 || 0"), 0);
    assert_eq!(test_expression("0 || 0 || 1"), 1);

    // --- Logical precedence ---
    assert_eq!(test_expression("0 || 1 && 0"), 0); // && before ||
    assert_eq!(test_expression("(0 || 1) && 0"), 0);

    // --- Ternary operator ---
    assert_eq!(test_expression("1 ? 2 : 3"), 2);
    assert_eq!(test_expression("0 ? 2 : 3"), 3);
    assert_eq!(test_expression("1 ? 0 ? 2 : 3 : 4"), 3);
    assert_eq!(test_expression("0 ? 1 : 2 ? 3 : 4"), 3);

    // --- Mixed complex expressions ---
    assert_eq!(test_expression("(1+2*3) == 7 && (4|1) == 5"), 1);
    assert_eq!(test_expression("!((3<1) == 0)"), 0);
    assert_eq!(test_expression("!0 && !0"), 1);
    assert_eq!(test_expression("!1 && !0"), 0);
    assert_eq!(test_expression("!!1 && !0"), 1);

    // --- Deep Ternary Nesting ---
    assert_eq!(test_expression("1 ? 10 + 5 : 20"), 15);
    assert_eq!(test_expression("0 ? 1 : 0 ? 2 : 3"), 3);
    assert_eq!(test_expression("1 ? (0 ? 1 : 2) : 3"), 2);
    assert_eq!(test_expression("10 + (1 ? 5 : 0) * 2"), 20);

    // --- Unary Chains ---
    assert_eq!(test_expression("! ~ -1"), 1);
    assert_eq!(test_expression("-5 * -2"), 10);

    // --- Precedence Boundary Tests ---
    assert_eq!(test_expression("1 == 1 | 2"), 3);
    assert_eq!(test_expression("1 + 2 < 4"), 1);
    assert_eq!(test_expression("1 | 2 && 0"), 0);

    // --- Complex Boolean Logic ---
    assert_eq!(test_expression("!((1 + 2 == 3) && (4 * 5 <= 20) || (0 ? 1 : 0))"), 0);

    // --- The Kitchen Sink ---
    assert_eq!(test_expression("(10 - 2 * 3 == 4) ? 50 : 100 + !0"), 50);
}

// --- Ours: the errors, and numbers that aren't plain decimals. ---

#[test]
fn errors() {
    let error = |str_: &str| eval(str_).unwrap_err();
    assert_eq!(error("1 / 0"), "Division by zero");
    assert_eq!(error("1 % (2 - 2)"), "Modulo by zero");
    assert_eq!(error("(1 + 2"), "Expected ')'");
    assert_eq!(error("1 ? 2"), "Expected ':'");
    assert_eq!(error("1 2"), "Invalid operator Number");
    assert_eq!(error("1 )"), "Trailing input");
    assert_eq!(error("* 2"), "Invalid expression");
    assert_eq!(error("a = 2"), "Invalid operator");
    assert_eq!(error("f(2)"), "Trailing input");
    assert_eq!(error("18446744073709551616"), "stoull argument out of range");
}

#[test]
fn numbers() {
    assert_eq!(test_expression("0x1F + 010"), 39);
    assert_eq!(test_expression("4u"), 4);
    assert_eq!(test_expression("18446744073709551615"), -1);
    assert_eq!(test_expression("undefined_word + 3"), 3);
}
