//! Whether an attribute holds only in a build that does not ship: a test build or a `cargo kani` build.

use crate::code::i18n::source::Token;

/// The most predicates inside one another the evaluation reads.
const DEEPEST: usize = 32;

/// The build that an attribute keeps its item for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gate {
    /// A test build (`test`, or the `test-support` feature, which only tests turn on).
    Test,
    /// A `cargo kani` build.
    Kani,
}

/// The atoms that are false in the evaluation; every other atom may be true or false.
#[derive(Clone, Copy)]
struct Off {
    test: bool,
    kani: bool,
}

/// The build that an item's attribute keeps it for: a `cfg(...)` whose predicate can hold in no build that ships, `#[test]` or
/// `#[kani::proof]`. `None` when the item may be in a build that ships.
pub(crate) fn of(body: &[Token]) -> Option<Gate> {
    match body {
        [Token::Ident(test)] if test == "test" => Some(Gate::Test),
        [Token::Ident(kani), Token::Punct(':'), Token::Punct(':'), Token::Ident(proof), ..] if kani == "kani" && proof.starts_with("proof") => {
            Some(Gate::Kani)
        }
        [Token::Ident(cfg), Token::Punct('('), predicate @ ..] if cfg == "cfg" => predicate_gate(predicate),
        _ => None,
    }
}

/// The build in which a `cfg_attr(...)` adds its attributes, when no build that ships is one.
pub(crate) fn added(body: &[Token]) -> Option<Gate> {
    match body {
        [Token::Ident(cfg), Token::Punct('('), predicate @ ..] if cfg == "cfg_attr" => predicate_gate(predicate),
        _ => None,
    }
}

/// The stronger of two gates: a `cargo kani` build over a test build.
pub(crate) fn stronger(first: Option<Gate>, second: Option<Gate>) -> Option<Gate> {
    match (first, second) {
        (Some(Gate::Kani), _) | (_, Some(Gate::Kani)) => Some(Gate::Kani),
        (one, other) => one.or(other),
    }
}

/// The gate of the predicate at the head of `predicate`.
fn predicate_gate(predicate: &[Token]) -> Option<Gate> {
    let never = |off| evaluate(predicate, off, 0).0 == Some(false);
    if never(Off { test: false, kani: true }) { Some(Gate::Kani) } else { never(Off { test: true, kani: true }).then_some(Gate::Test) }
}

/// Reads one predicate at the head of `tokens`: its value with the atoms of `off` false (`None`: either) and what follows it.
fn evaluate(tokens: &[Token], off: Off, depth: usize) -> (Option<bool>, &[Token]) {
    match tokens {
        // Past this depth nothing is read: the predicate's value is not known.
        [Token::Ident(word), Token::Punct('('), ..] if matches!(word.as_str(), "any" | "all" | "not") && depth >= DEEPEST => (None, &[]),
        [Token::Ident(word), Token::Punct('('), rest @ ..] if matches!(word.as_str(), "any" | "all" | "not") => {
            let mut values = Vec::new();
            let mut at = rest;
            while let Some(first) = at.first() {
                if *first == Token::Punct(')') {
                    at = at.get(1..).unwrap_or_default();
                    break;
                }
                if *first == Token::Punct(',') {
                    at = at.get(1..).unwrap_or_default();
                    continue;
                }
                let (value, after) = evaluate(at, off, depth + 1);
                values.push(value);
                at = if after.len() < at.len() { after } else { at.get(1..).unwrap_or_default() };
            }
            (combine(word, &values), at)
        }
        [Token::Ident(word), Token::Punct('='), Token::Text { text, .. }, rest @ ..] => {
            let test_only = word == "feature" && matches!(text.as_str(), "test-support" | "test");
            ((test_only && off.test).then_some(false), rest)
        }
        [Token::Ident(word), rest @ ..] => {
            let is_off = (word == "test" && off.test) || (word == "kani" && off.kani);
            (is_off.then_some(false), rest)
        }
        [_, rest @ ..] => (None, rest),
        [] => (None, &[]),
    }
}

/// The value of `any`, `all` or `not` over `values`.
fn combine(word: &str, values: &[Option<bool>]) -> Option<bool> {
    let all_are = |wanted: bool| values.iter().all(|v| *v == Some(wanted));
    match word {
        "not" => values.first().copied().flatten().map(|v| !v),
        "any" if values.contains(&Some(true)) => Some(true),
        "any" => all_are(false).then_some(false),
        _ if values.contains(&Some(false)) => Some(false),
        _ => all_are(true).then_some(true),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/gate/tests.rs"]
mod tests;
