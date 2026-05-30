//! Hand-written static-codegen BubFns parser, validating the design from
//! `mpl::fast` on a backtracking-heavy grammar (~99 rules).
//!
//! This is the reference for what mpl-macro Phase B will generate. The
//! grammar matches `examples/paren_bench/bub.mplg` exactly.

use mpl::fast::{kind, ParserState};

/// User variable ids. Sequential, kept in grammar declaration order so the
/// generated AST tokens are easy to read.
pub mod var {
    pub const BUBFNS: u32 = 0;
    pub const ZERO_OR_MORE_BUB_FNS: u32 = 1;
    pub const SPACE_AND_BUB_FN: u32 = 2;
    pub const BUB_FN: u32 = 3;
    pub const BUB_FN1: u32 = 4;
    pub const BUB_FN2: u32 = 5;
    pub const BUB_FN3: u32 = 6;
    pub const BUB_FN4: u32 = 7;
    pub const SUM_AND_SPACE: u32 = 8;
    pub const OR_OR_EXPR_AND_SPACE: u32 = 9;
    pub const OR_OR_EXPR: u32 = 10;
    pub const OR_OR_EXPR1: u32 = 11;
    pub const OR_OR: u32 = 12;
    pub const AND_AND_EXPR: u32 = 13;
    pub const AND_AND_EXPR1: u32 = 14;
    pub const AND_AND: u32 = 15;
    pub const COMPARISON_EXPR: u32 = 16;
    pub const COMPARISON_EXPR1: u32 = 17;
    pub const COMPARISON: u32 = 18;
    pub const COMPARISON1: u32 = 19;
    pub const COMPARISON2: u32 = 20;
    pub const COMPARISON3: u32 = 21;
    pub const COMPARISON4: u32 = 22;
    pub const COMPARISON5: u32 = 23;
    pub const EQ_EQ: u32 = 24;
    pub const NE: u32 = 25;
    pub const GE: u32 = 26;
    pub const LE: u32 = 27;
    pub const GT: u32 = 28;
    pub const LT: u32 = 29;
    pub const SUM: u32 = 30;
    pub const ZERO_OR_MORE_PLUS_OR_MINUS_AND_TERMS: u32 = 31;
    pub const PLUS_OR_MINUS_AND_TERM: u32 = 32;
    pub const TERM: u32 = 33;
    pub const ZERO_OR_MORE_STAR_OR_SLASH_AND_FACTORS: u32 = 34;
    pub const STAR_OR_SLASH_AND_FACTOR: u32 = 35;
    pub const FACTOR: u32 = 36;
    pub const POWER: u32 = 37;
    pub const POWER_AND_FACTOR: u32 = 38;
    pub const ATOM: u32 = 39;
    pub const ATOM1: u32 = 40;
    pub const ATOM2: u32 = 41;
    pub const ATOM3: u32 = 42;
    pub const ATOM4: u32 = 43;
    pub const ATOM5: u32 = 44;
    pub const VARIABLE: u32 = 45;
    pub const VARIABLE1: u32 = 46;
    pub const VARIABLE2: u32 = 47;
    pub const VARIABLE3: u32 = 48;
    pub const VARIABLE4: u32 = 49;
    pub const VARIABLE5: u32 = 50;
    pub const VARIABLE6: u32 = 51;
    pub const VARIABLE7: u32 = 52;
    pub const VARIABLE8: u32 = 53;
    pub const VARIABLE9: u32 = 54;
    pub const UPPERCASE_X: u32 = 55;
    pub const UPPERCASE_Y: u32 = 56;
    pub const UPPERCASE_Z: u32 = 57;
    pub const LOWERCASE_X: u32 = 58;
    pub const LOWERCASE_Y: u32 = 59;
    pub const LOWERCASE_Z: u32 = 60;
    pub const UPPERCASE_N: u32 = 61;
    pub const LOWERCASE_N: u32 = 62;
    pub const UPPERCASE_F: u32 = 63;
    pub const UPPERCASE_S: u32 = 64;
    pub const CONSTANT: u32 = 65;
    pub const CONSTANT1: u32 = 66;
    pub const E: u32 = 67;
    pub const PI: u32 = 68;
    pub const FUNCTION: u32 = 69;
    pub const FUNCTION1: u32 = 70;
    pub const FUNCTION2: u32 = 71;
    pub const FUNCTION3: u32 = 72;
    pub const FUNCTION4: u32 = 73;
    pub const SINE: u32 = 74;
    pub const COSINE: u32 = 75;
    pub const TANGENT: u32 = 76;
    pub const LN: u32 = 77;
    pub const LG: u32 = 78;
    pub const EXPR_IN_PARENTHESES: u32 = 79;
    pub const EXPR_AND_CLOSE: u32 = 80;
    pub const INTEGER_LITERAL: u32 = 81;
    pub const FLOAT_LITERAL: u32 = 82;
    pub const POINT_AND_DEC_LITERAL: u32 = 83;
    pub const DEC_LITERAL: u32 = 84;
    pub const ZERO_OR_MORE_DEC_DIGITS: u32 = 85;
    pub const DEC_DIGIT: u32 = 86;
    pub const DEC_DIGIT1: u32 = 87;
    pub const DEC_DIGIT2: u32 = 88;
    pub const DEC_DIGIT3: u32 = 89;
    pub const DEC_DIGIT4: u32 = 90;
    pub const DEC_DIGIT5: u32 = 91;
    pub const DEC_DIGIT6: u32 = 92;
    pub const DEC_DIGIT7: u32 = 93;
    pub const DEC_DIGIT8: u32 = 94;
    pub const PLUS_OR_MINUS: u32 = 95;
    pub const PLUS_OR_MINUS1: u32 = 96;
    pub const PLUS: u32 = 97;
    pub const MINUS: u32 = 98;
    pub const STAR_OR_SLASH: u32 = 99;
    pub const STAR_OR_SLASH1: u32 = 100;
    pub const STAR: u32 = 101;
    pub const SLASH: u32 = 102;
    pub const SPACE: u32 = 103;
}

// =========================================================================
// Helpers (const-generic over EMIT). Each rule fn takes `EMIT` and routes
// `if EMIT { ... }` around every token-buffer write; at the EMIT=false
// instantiation the compiler eliminates the writes entirely, giving a
// pure-recognition path identical in cost to peg's `Result<(), _>`.
// =========================================================================

#[inline(always)]
fn match_char_emit<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32, c: u8) -> Option<u32> {
    let p = pos as usize;
    if p < state.input.len() && state.input[p] == c {
        if EMIT {
            state.push_leaf(kind::TERMINAL, pos, pos + 1);
        }
        Some(pos + 1)
    } else {
        state.note_failure_at(pos);
        None
    }
}

#[inline(always)]
fn match_str_emit<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
    s: &[u8],
) -> Option<u32> {
    let p = pos as usize;
    let end = p + s.len();
    if end <= state.input.len() && &state.input[p..end] == s {
        if EMIT {
            state.push_leaf(kind::TERMINAL, pos, end as u32);
        }
        Some(end as u32)
    } else {
        state.note_failure_at(pos);
        None
    }
}

#[inline(always)]
fn match_empty_emit<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> u32 {
    if EMIT {
        state.push_leaf(kind::EMPTY, pos, pos);
    }
    pos
}

// =========================================================================
// Macros for the most common rule shapes. Each generates one const-generic
// `fn` matching the static-codegen template.
// =========================================================================

/// `A = X Y / f` where both X and Y are variable references.
macro_rules! rule_seq_vv {
    ($name:ident, $kind:expr, $first:ident, $second:ident) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end_b) = $first::<EMIT>(state, pos) {
                if let Ok(end_c) = $second::<EMIT>(state, end_b) {
                    if EMIT {
                        state.push_end($kind, end_c, s);
                    }
                    return Ok(end_c);
                }
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

/// `A = X Y / Z` where X, Y, Z are all variable references.
macro_rules! rule_seq_vv_or_v {
    ($name:ident, $kind:expr, $first:ident, $second:ident, $alt:ident) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end_b) = $first::<EMIT>(state, pos) {
                if let Ok(end_c) = $second::<EMIT>(state, end_b) {
                    if EMIT {
                        state.push_end($kind, end_c, s);
                    }
                    return Ok(end_c);
                }
            }
            if EMIT {
                state.truncate(cp);
            }
            // Second choice: variable Z, wrapped
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end) = $alt::<EMIT>(state, pos) {
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

/// `A = X Y / ()` — second choice is the Empty terminal.
macro_rules! rule_seq_vv_or_empty {
    ($name:ident, $kind:expr, $first:ident, $second:ident) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end_b) = $first::<EMIT>(state, pos) {
                if let Ok(end_c) = $second::<EMIT>(state, end_b) {
                    if EMIT {
                        state.push_end($kind, end_c, s);
                    }
                    return Ok(end_c);
                }
            }
            if EMIT {
                state.truncate(cp);
            }
            Ok(match_empty_emit::<EMIT>(state, pos))
        }
    };
}

/// `A = X () / Y` — choice cascade.
macro_rules! rule_cascade {
    ($name:ident, $kind:expr, $first:ident, $alt:ident) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end) = $first::<EMIT>(state, pos) {
                let _ = match_empty_emit::<EMIT>(state, end);
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            // Second choice: variable Y, wrapped
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end) = $alt::<EMIT>(state, pos) {
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

/// `A = { Char(c) } () / f` — terminal-char wrapper rule.
macro_rules! rule_term_char {
    ($name:ident, $kind:expr, $c:expr) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Some(end) = match_char_emit::<EMIT>(state, pos, $c) {
                let _ = match_empty_emit::<EMIT>(state, end);
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

/// `A = { Str(s) } () / f` — terminal-str wrapper rule.
macro_rules! rule_term_str {
    ($name:ident, $kind:expr, $s:expr) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Some(end) = match_str_emit::<EMIT>(state, pos, $s) {
                let _ = match_empty_emit::<EMIT>(state, end);
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

// =========================================================================
// Top-level: BubFns
// =========================================================================

// `BubFns = BubFn ZeroOrMoreBubFns / f`
rule_seq_vv!(
    parse_bub_fns,
    var::BUBFNS,
    parse_bub_fn,
    parse_zero_or_more_bub_fns
);

// `ZeroOrMoreBubFns = SpaceAndBubFn ZeroOrMoreBubFns / ()`
rule_seq_vv_or_empty!(
    parse_zero_or_more_bub_fns,
    var::ZERO_OR_MORE_BUB_FNS,
    parse_space_and_bub_fn,
    parse_zero_or_more_bub_fns
);

// `SpaceAndBubFn = Space BubFn / f`
rule_seq_vv!(
    parse_space_and_bub_fn,
    var::SPACE_AND_BUB_FN,
    parse_space,
    parse_bub_fn
);

// `BubFn = SumAndSpace BubFn1 / f`
rule_seq_vv!(
    parse_bub_fn,
    var::BUB_FN,
    parse_sum_and_space,
    parse_bub_fn1
);
rule_seq_vv!(
    parse_bub_fn1,
    var::BUB_FN1,
    parse_sum_and_space,
    parse_bub_fn2
);
rule_seq_vv!(
    parse_bub_fn2,
    var::BUB_FN2,
    parse_sum_and_space,
    parse_bub_fn3
);
rule_seq_vv!(
    parse_bub_fn3,
    var::BUB_FN3,
    parse_or_or_expr_and_space,
    parse_bub_fn4
);

// `BubFn4 = Sum () / f`
#[inline(always)]
fn parse_bub_fn4<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::BUB_FN4, pos)
    } else {
        0
    };
    if let Ok(end) = parse_sum::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::BUB_FN4, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// `SumAndSpace = Sum Space / f`
rule_seq_vv!(
    parse_sum_and_space,
    var::SUM_AND_SPACE,
    parse_sum,
    parse_space
);

// `OrOrExprAndSpace = OrOrExpr Space / f`
rule_seq_vv!(
    parse_or_or_expr_and_space,
    var::OR_OR_EXPR_AND_SPACE,
    parse_or_or_expr,
    parse_space
);

// =========================================================================
// OrOr / AndAnd / Comparison
// =========================================================================

// `OrOrExpr = AndAndExpr OrOrExpr1 / AndAndExpr` (re-evaluation)
rule_seq_vv_or_v!(
    parse_or_or_expr,
    var::OR_OR_EXPR,
    parse_and_and_expr,
    parse_or_or_expr1,
    parse_and_and_expr
);

// `OrOrExpr1 = OrOr OrOrExpr / f`
rule_seq_vv!(
    parse_or_or_expr1,
    var::OR_OR_EXPR1,
    parse_or_or,
    parse_or_or_expr
);

// `OrOr = { Str("||") } () / f`
rule_term_str!(parse_or_or, var::OR_OR, b"||");

// `AndAndExpr = ComparisonExpr AndAndExpr1 / ComparisonExpr` (re-evaluation)
rule_seq_vv_or_v!(
    parse_and_and_expr,
    var::AND_AND_EXPR,
    parse_comparison_expr,
    parse_and_and_expr1,
    parse_comparison_expr
);

// `AndAndExpr1 = AndAnd AndAndExpr / f`
rule_seq_vv!(
    parse_and_and_expr1,
    var::AND_AND_EXPR1,
    parse_and_and,
    parse_and_and_expr
);

// `AndAnd = { Str("&&") } () / f`
rule_term_str!(parse_and_and, var::AND_AND, b"&&");

// `ComparisonExpr = Sum ComparisonExpr1 / f`
rule_seq_vv!(
    parse_comparison_expr,
    var::COMPARISON_EXPR,
    parse_sum,
    parse_comparison_expr1
);

// `ComparisonExpr1 = Comparison Sum / f`
rule_seq_vv!(
    parse_comparison_expr1,
    var::COMPARISON_EXPR1,
    parse_comparison,
    parse_sum
);

// `Comparison = EqEq () / Comparison1` (cascade)
rule_cascade!(
    parse_comparison,
    var::COMPARISON,
    parse_eq_eq,
    parse_comparison1
);
rule_cascade!(
    parse_comparison1,
    var::COMPARISON1,
    parse_ne,
    parse_comparison2
);
rule_cascade!(
    parse_comparison2,
    var::COMPARISON2,
    parse_ge,
    parse_comparison3
);
rule_cascade!(
    parse_comparison3,
    var::COMPARISON3,
    parse_le,
    parse_comparison4
);
rule_cascade!(
    parse_comparison4,
    var::COMPARISON4,
    parse_gt,
    parse_comparison5
);

// `Comparison5 = Lt () / f` — last in cascade, no fallback variable
#[inline(always)]
fn parse_comparison5<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::COMPARISON5, pos)
    } else {
        0
    };
    if let Ok(end) = parse_lt::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::COMPARISON5, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

rule_term_str!(parse_eq_eq, var::EQ_EQ, b"==");
rule_term_str!(parse_ne, var::NE, b"!=");
rule_term_str!(parse_ge, var::GE, b">=");
rule_term_str!(parse_le, var::LE, b"<=");
rule_term_char!(parse_gt, var::GT, b'>');
rule_term_char!(parse_lt, var::LT, b'<');

// =========================================================================
// Sum, Term, Factor, Power
// =========================================================================

// `Sum = Term ZeroOrMorePlusOrMinusAndTerms / f`
rule_seq_vv!(
    parse_sum,
    var::SUM,
    parse_term,
    parse_zero_or_more_plus_or_minus_and_terms
);

// `ZeroOrMorePlusOrMinusAndTerms = PlusOrMinusAndTerm ZeroOrMorePlusOrMinusAndTerms / ()`
rule_seq_vv_or_empty!(
    parse_zero_or_more_plus_or_minus_and_terms,
    var::ZERO_OR_MORE_PLUS_OR_MINUS_AND_TERMS,
    parse_plus_or_minus_and_term,
    parse_zero_or_more_plus_or_minus_and_terms
);

// `PlusOrMinusAndTerm = PlusOrMinus Term / f`
rule_seq_vv!(
    parse_plus_or_minus_and_term,
    var::PLUS_OR_MINUS_AND_TERM,
    parse_plus_or_minus,
    parse_term
);

// `Term = Factor ZeroOrMoreStarOrSlashAndFactors / f`
rule_seq_vv!(
    parse_term,
    var::TERM,
    parse_factor,
    parse_zero_or_more_star_or_slash_and_factors
);

// `ZeroOrMoreStarOrSlashAndFactors = StarOrSlashAndFactor ZeroOrMoreStarOrSlashAndFactors / ()`
rule_seq_vv_or_empty!(
    parse_zero_or_more_star_or_slash_and_factors,
    var::ZERO_OR_MORE_STAR_OR_SLASH_AND_FACTORS,
    parse_star_or_slash_and_factor,
    parse_zero_or_more_star_or_slash_and_factors
);

// `StarOrSlashAndFactor = StarOrSlash Factor / f`
rule_seq_vv!(
    parse_star_or_slash_and_factor,
    var::STAR_OR_SLASH_AND_FACTOR,
    parse_star_or_slash,
    parse_factor
);

// `Factor = PlusOrMinus Factor / Power` (re-evaluation pattern)
rule_seq_vv_or_v!(
    parse_factor,
    var::FACTOR,
    parse_plus_or_minus,
    parse_factor,
    parse_power
);

// `Power = Atom PowerAndFactor / Atom` (re-evaluation)
rule_seq_vv_or_v!(
    parse_power,
    var::POWER,
    parse_atom,
    parse_power_and_factor,
    parse_atom
);

// `PowerAndFactor = { Char('^') } Factor / f`
#[inline(always)]
fn parse_power_and_factor<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::POWER_AND_FACTOR, pos)
    } else {
        0
    };
    if let Some(end_b) = match_char_emit::<EMIT>(state, pos, b'^') {
        if let Ok(end_c) = parse_factor::<EMIT>(state, end_b) {
            if EMIT {
                state.push_end(var::POWER_AND_FACTOR, end_c, s);
            }
            return Ok(end_c);
        }
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// =========================================================================
// Atom (cascade)
// =========================================================================

rule_cascade!(
    parse_atom,
    var::ATOM,
    parse_expr_in_parentheses,
    parse_atom1
);
rule_cascade!(parse_atom1, var::ATOM1, parse_float_literal, parse_atom2);
rule_cascade!(parse_atom2, var::ATOM2, parse_integer_literal, parse_atom3);
rule_cascade!(parse_atom3, var::ATOM3, parse_function, parse_atom4);
rule_cascade!(parse_atom4, var::ATOM4, parse_variable, parse_atom5);

// `Atom5 = Constant () / f` — last in cascade
#[inline(always)]
fn parse_atom5<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::ATOM5, pos)
    } else {
        0
    };
    if let Ok(end) = parse_constant::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::ATOM5, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// =========================================================================
// Variable (cascade)
// =========================================================================

rule_cascade!(
    parse_variable,
    var::VARIABLE,
    parse_uppercase_x,
    parse_variable1
);
rule_cascade!(
    parse_variable1,
    var::VARIABLE1,
    parse_uppercase_y,
    parse_variable2
);
rule_cascade!(
    parse_variable2,
    var::VARIABLE2,
    parse_uppercase_z,
    parse_variable3
);
rule_cascade!(
    parse_variable3,
    var::VARIABLE3,
    parse_lowercase_x,
    parse_variable4
);
rule_cascade!(
    parse_variable4,
    var::VARIABLE4,
    parse_lowercase_y,
    parse_variable5
);
rule_cascade!(
    parse_variable5,
    var::VARIABLE5,
    parse_lowercase_z,
    parse_variable6
);
rule_cascade!(
    parse_variable6,
    var::VARIABLE6,
    parse_uppercase_n,
    parse_variable7
);
rule_cascade!(
    parse_variable7,
    var::VARIABLE7,
    parse_lowercase_n,
    parse_variable8
);
rule_cascade!(
    parse_variable8,
    var::VARIABLE8,
    parse_uppercase_f,
    parse_variable9
);

// `Variable9 = UppercaseS () / f` — terminal of cascade
#[inline(always)]
fn parse_variable9<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::VARIABLE9, pos)
    } else {
        0
    };
    if let Ok(end) = parse_uppercase_s::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::VARIABLE9, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

rule_term_char!(parse_uppercase_x, var::UPPERCASE_X, b'X');
rule_term_char!(parse_uppercase_y, var::UPPERCASE_Y, b'Y');
rule_term_char!(parse_uppercase_z, var::UPPERCASE_Z, b'Z');
rule_term_char!(parse_lowercase_x, var::LOWERCASE_X, b'x');
rule_term_char!(parse_lowercase_y, var::LOWERCASE_Y, b'y');
rule_term_char!(parse_lowercase_z, var::LOWERCASE_Z, b'z');
rule_term_char!(parse_uppercase_n, var::UPPERCASE_N, b'N');
rule_term_char!(parse_lowercase_n, var::LOWERCASE_N, b'n');
rule_term_char!(parse_uppercase_f, var::UPPERCASE_F, b'F');
rule_term_char!(parse_uppercase_s, var::UPPERCASE_S, b'S');

// =========================================================================
// Constant
// =========================================================================

rule_cascade!(parse_constant, var::CONSTANT, parse_e, parse_constant1);

// `Constant1 = Pi () / f`
#[inline(always)]
fn parse_constant1<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::CONSTANT1, pos)
    } else {
        0
    };
    if let Ok(end) = parse_pi::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::CONSTANT1, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

rule_term_char!(parse_e, var::E, b'E');
rule_term_str!(parse_pi, var::PI, b"PI");

// =========================================================================
// Function
// =========================================================================

rule_cascade!(parse_function, var::FUNCTION, parse_sine, parse_function1);
rule_cascade!(
    parse_function1,
    var::FUNCTION1,
    parse_cosine,
    parse_function2
);
rule_cascade!(
    parse_function2,
    var::FUNCTION2,
    parse_tangent,
    parse_function3
);
rule_cascade!(parse_function3, var::FUNCTION3, parse_ln, parse_function4);

// `Function4 = Lg () / f`
#[inline(always)]
fn parse_function4<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::FUNCTION4, pos)
    } else {
        0
    };
    if let Ok(end) = parse_lg::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::FUNCTION4, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// `Sine = { Str("sin") } Factor / f` — sequence of terminal then variable
macro_rules! rule_term_str_then_var {
    ($name:ident, $kind:expr, $s:expr, $second:ident) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Some(end_b) = match_str_emit::<EMIT>(state, pos, $s) {
                if let Ok(end_c) = $second::<EMIT>(state, end_b) {
                    if EMIT {
                        state.push_end($kind, end_c, s);
                    }
                    return Ok(end_c);
                }
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

rule_term_str_then_var!(parse_sine, var::SINE, b"sin", parse_factor);
rule_term_str_then_var!(parse_cosine, var::COSINE, b"cos", parse_factor);
rule_term_str_then_var!(parse_tangent, var::TANGENT, b"tan", parse_factor);
rule_term_str_then_var!(parse_ln, var::LN, b"ln", parse_factor);
rule_term_str_then_var!(parse_lg, var::LG, b"lg", parse_factor);

// =========================================================================
// Delimiters
// =========================================================================

// `ExprInParentheses = { Char('(') } ExprAndClose / f`
#[inline(always)]
fn parse_expr_in_parentheses<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::EXPR_IN_PARENTHESES, pos)
    } else {
        0
    };
    if let Some(end_b) = match_char_emit::<EMIT>(state, pos, b'(') {
        if let Ok(end_c) = parse_expr_and_close::<EMIT>(state, end_b) {
            if EMIT {
                state.push_end(var::EXPR_IN_PARENTHESES, end_c, s);
            }
            return Ok(end_c);
        }
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// `ExprAndClose = Sum { Char(')') } / f`
#[inline(always)]
fn parse_expr_and_close<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::EXPR_AND_CLOSE, pos)
    } else {
        0
    };
    if let Ok(end_b) = parse_sum::<EMIT>(state, pos) {
        if let Some(end_c) = match_char_emit::<EMIT>(state, end_b, b')') {
            if EMIT {
                state.push_end(var::EXPR_AND_CLOSE, end_c, s);
            }
            return Ok(end_c);
        }
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// =========================================================================
// Numeric literals
// =========================================================================

// `IntegerLiteral = DecLiteral () / f`
#[inline(always)]
fn parse_integer_literal<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::INTEGER_LITERAL, pos)
    } else {
        0
    };
    if let Ok(end) = parse_dec_literal::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::INTEGER_LITERAL, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// `FloatLiteral = DecLiteral PointAndDecLiteral / f`
rule_seq_vv!(
    parse_float_literal,
    var::FLOAT_LITERAL,
    parse_dec_literal,
    parse_point_and_dec_literal
);

// `PointAndDecLiteral = { Char('.') } DecLiteral / f`
#[inline(always)]
fn parse_point_and_dec_literal<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::POINT_AND_DEC_LITERAL, pos)
    } else {
        0
    };
    if let Some(end_b) = match_char_emit::<EMIT>(state, pos, b'.') {
        if let Ok(end_c) = parse_dec_literal::<EMIT>(state, end_b) {
            if EMIT {
                state.push_end(var::POINT_AND_DEC_LITERAL, end_c, s);
            }
            return Ok(end_c);
        }
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

// `DecLiteral = DecDigit ZeroOrMoreDecDigits / f`
rule_seq_vv!(
    parse_dec_literal,
    var::DEC_LITERAL,
    parse_dec_digit,
    parse_zero_or_more_dec_digits
);

// `ZeroOrMoreDecDigits = DecDigit ZeroOrMoreDecDigits / ()`
rule_seq_vv_or_empty!(
    parse_zero_or_more_dec_digits,
    var::ZERO_OR_MORE_DEC_DIGITS,
    parse_dec_digit,
    parse_zero_or_more_dec_digits
);

// `DecDigit = { Char('0') } () / DecDigit1` (cascade)
// ...
// `DecDigit8 = { Char('8') } () / { Char('9') }` — last cascades to a TERMINAL
//
// We use the rule_cascade macro for DecDigit through DecDigit7, and write
// DecDigit8 inline (since its second choice is a terminal, not a variable).

#[inline(always)]
fn parse_dec_digit<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::DEC_DIGIT, pos)
    } else {
        0
    };
    if let Some(end) = match_char_emit::<EMIT>(state, pos, b'0') {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::DEC_DIGIT, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    let s = if EMIT {
        state.push_start(var::DEC_DIGIT, pos)
    } else {
        0
    };
    if let Ok(end) = parse_dec_digit1::<EMIT>(state, pos) {
        if EMIT {
            state.push_end(var::DEC_DIGIT, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

macro_rules! rule_dec_digit_step {
    ($name:ident, $kind:expr, $byte:expr, $next:ident) => {
        #[inline(always)]
        fn $name<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
            let cp = if EMIT { state.checkpoint() } else { 0 };
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Some(end) = match_char_emit::<EMIT>(state, pos, $byte) {
                let _ = match_empty_emit::<EMIT>(state, end);
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            let s = if EMIT {
                state.push_start($kind, pos)
            } else {
                0
            };
            if let Ok(end) = $next::<EMIT>(state, pos) {
                if EMIT {
                    state.push_end($kind, end, s);
                }
                return Ok(end);
            }
            if EMIT {
                state.truncate(cp);
            }
            Err(())
        }
    };
}

rule_dec_digit_step!(parse_dec_digit1, var::DEC_DIGIT1, b'1', parse_dec_digit2);
rule_dec_digit_step!(parse_dec_digit2, var::DEC_DIGIT2, b'2', parse_dec_digit3);
rule_dec_digit_step!(parse_dec_digit3, var::DEC_DIGIT3, b'3', parse_dec_digit4);
rule_dec_digit_step!(parse_dec_digit4, var::DEC_DIGIT4, b'4', parse_dec_digit5);
rule_dec_digit_step!(parse_dec_digit5, var::DEC_DIGIT5, b'5', parse_dec_digit6);
rule_dec_digit_step!(parse_dec_digit6, var::DEC_DIGIT6, b'6', parse_dec_digit7);
rule_dec_digit_step!(parse_dec_digit7, var::DEC_DIGIT7, b'7', parse_dec_digit8);

// `DecDigit8 = { Char('8') } () / { Char('9') }` — second choice is a TERMINAL.
// In mpl semantics, a terminal second choice is returned directly without
// wrapping in DecDigit8.
#[inline(always)]
fn parse_dec_digit8<const EMIT: bool>(state: &mut ParserState<'_>, pos: u32) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::DEC_DIGIT8, pos)
    } else {
        0
    };
    if let Some(end) = match_char_emit::<EMIT>(state, pos, b'8') {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::DEC_DIGIT8, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    // Second choice: { Char('9') } returned directly
    if let Some(end) = match_char_emit::<EMIT>(state, pos, b'9') {
        return Ok(end);
    }
    Err(())
}

// =========================================================================
// Operator wrappers
// =========================================================================

rule_cascade!(
    parse_plus_or_minus,
    var::PLUS_OR_MINUS,
    parse_plus,
    parse_plus_or_minus1
);

// `PlusOrMinus1 = Minus () / f`
#[inline(always)]
fn parse_plus_or_minus1<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::PLUS_OR_MINUS1, pos)
    } else {
        0
    };
    if let Ok(end) = parse_minus::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::PLUS_OR_MINUS1, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

rule_term_char!(parse_plus, var::PLUS, b'+');
rule_term_char!(parse_minus, var::MINUS, b'-');

rule_cascade!(
    parse_star_or_slash,
    var::STAR_OR_SLASH,
    parse_star,
    parse_star_or_slash1
);

// `StarOrSlash1 = Slash () / f`
#[inline(always)]
fn parse_star_or_slash1<const EMIT: bool>(
    state: &mut ParserState<'_>,
    pos: u32,
) -> Result<u32, ()> {
    let cp = if EMIT { state.checkpoint() } else { 0 };
    let s = if EMIT {
        state.push_start(var::STAR_OR_SLASH1, pos)
    } else {
        0
    };
    if let Ok(end) = parse_slash::<EMIT>(state, pos) {
        let _ = match_empty_emit::<EMIT>(state, end);
        if EMIT {
            state.push_end(var::STAR_OR_SLASH1, end, s);
        }
        return Ok(end);
    }
    if EMIT {
        state.truncate(cp);
    }
    Err(())
}

rule_term_char!(parse_star, var::STAR, b'*');
rule_term_char!(parse_slash, var::SLASH, b'/');

// `Space = { Char(' ') } () / f`
rule_term_char!(parse_space, var::SPACE, b' ');

// =========================================================================
// Public entry
// =========================================================================

/// Recognise + emit tokens, but return only `bool`. Mirrors what pest does.
pub fn recognize(input: &str) -> bool {
    let mut state = ParserState::new(input.as_bytes());
    matches!(parse_bub_fns::<true>(&mut state, 0), Ok(end) if end as usize == input.len())
}

/// Pure recognition: token writes elided at the EMIT=false instantiation.
/// Apples-to-apples with `peg`'s `Result<(), _>` return.
pub fn recognize_only(input: &str) -> bool {
    let mut state = ParserState::new_check(input.as_bytes());
    matches!(parse_bub_fns::<false>(&mut state, 0), Ok(end) if end as usize == input.len())
}
