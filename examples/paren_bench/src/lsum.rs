//! Left-associative arithmetic-like grammar shared by mpl (Squirrel) and
//! peg (`#[cache_left_rec]`) for direct LR-parsing performance comparison.
//!
//! Grammar:
//! ```text
//! LSum = LSum N / N
//! N    = '1' / '2' / '3'
//! ```
//!
//! For input "12321" the left-associative parse is
//! `LSum(LSum(LSum(LSum(N1, N2), N3), N2), N1)` — N-1 nested LSum nodes.

use std::collections::HashMap;

use mpl::output::Output;
use mpl::parser::Parser;
use mpl::rules::{RightRule, RightRuleKind, Rules};
use mpl::span::{Len, Start, StartAndLenSpan};
use mpl::symbols::{StrTerminal, Variable};
use mpl::trees::AST;

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
pub enum LSumVariable {
    LSum,
    N,
    N1,
    N2,
}

impl Variable for LSumVariable {}

pub type LSumSpan = StartAndLenSpan<u32, u32>;
pub type LSumAst = AST<LSumVariable, LSumSpan, ()>;

pub struct LSumParser;

impl<'i, V, P, L, R, O> Parser<'i, str, StrTerminal<'i>, V, StartAndLenSpan<P, L>, P, R, O>
    for LSumParser
where
    V: Variable,
    P: Start<str, L>,
    L: Len<str, P>,
    R: Rules<StrTerminal<'i>, V>,
    O: Output<'i, str, V, StartAndLenSpan<P, L>>,
{
}

pub fn make_rules() -> HashMap<LSumVariable, RightRule<StrTerminal<'static>, LSumVariable>> {
    use LSumVariable::*;
    use RightRuleKind as K;

    let mut rules = HashMap::new();
    rules.insert(
        LSum,
        RightRule::from_right_rule_kind((K::V(LSum), K::V(N)), K::V(N)),
    );
    rules.insert(
        N,
        RightRule::from_right_rule_kind((K::T(StrTerminal::Char('1')), K::Empty), K::V(N1)),
    );
    rules.insert(
        N1,
        RightRule::from_right_rule_kind((K::T(StrTerminal::Char('2')), K::Empty), K::V(N2)),
    );
    rules.insert(
        N2,
        RightRule::from_right_rule_kind((K::T(StrTerminal::Char('3')), K::Empty), K::Failure),
    );
    rules
}

pub fn squirrel_parse(input: &str) -> Result<LSumAst, LSumAst> {
    let parser = LSumParser;
    let rules = make_rules();
    let span = StartAndLenSpan::<u32, u32>::from_start_len(0, input.len() as u32);
    parser.squirrel_parse(input, &rules, &LSumVariable::LSum, &span)
}

/// Recognition-only Squirrel: position-only memo, no AST construction.
/// Apples-to-apples with peg's `#[cache_left_rec]` returning `()`.
pub fn squirrel_recognize(input: &str) -> bool {
    let parser = LSumParser;
    let rules = make_rules();
    let span = StartAndLenSpan::<u32, u32>::from_start_len(0, input.len() as u32);
    Parser::<'_, _, _, _, _, _, _, ()>::squirrel_recognize(
        &parser,
        input,
        &rules,
        &LSumVariable::LSum,
        &span,
    )
}

/// peg-equivalent grammar using `#[cache_left_rec]` (van Rossum's
/// seed-growing, the same family as Warth).
pub mod peg_lsum {
    peg::parser! {
        pub grammar lsum_grammar() for str {
            pub rule entry() = sum() ![_]

            #[cache_left_rec]
            rule sum() = sum() n() / n()

            rule n() = ['1' | '2' | '3']
        }
    }

    pub fn parse(input: &str) -> bool {
        lsum_grammar::entry(input).is_ok()
    }
}

/// Generate a string of `n` digits cycling 1→2→3→1→…, exercising the
/// left-recursive rule N times.
pub fn input_of(n: usize) -> String {
    let alphabet = [b'1', b'2', b'3'];
    let mut s = String::with_capacity(n);
    for i in 0..n {
        s.push(alphabet[i % 3] as char);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agree_on_valid_inputs() {
        for n in [1, 2, 4, 8, 16, 64] {
            let s = input_of(n);
            assert!(squirrel_parse(&s).is_ok(), "mpl-squirrel: {s:?}");
            assert!(squirrel_recognize(&s), "mpl-squirrel-recognize: {s:?}");
            assert!(
                crate::mpl_fast_gen::LSumFastParser.fast_recognize_only(s.as_bytes()),
                "mpl-fast-gen-LR: {s:?}"
            );
            assert!(peg_lsum::parse(&s), "peg: {s:?}");
        }
    }

    #[test]
    fn agree_on_rejection() {
        for s in ["", "9", "129", "1239"] {
            assert!(
                squirrel_parse(s).is_err(),
                "mpl-squirrel should reject {s:?}"
            );
            assert!(
                !squirrel_recognize(s),
                "mpl-squirrel-recognize should reject {s:?}"
            );
            assert!(
                !crate::mpl_fast_gen::LSumFastParser.fast_recognize_only(s.as_bytes()),
                "mpl-fast-gen-LR should reject {s:?}"
            );
            assert!(!peg_lsum::parse(s), "peg should reject {s:?}");
        }
    }
}
