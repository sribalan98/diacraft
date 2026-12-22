//! The work a text function does is charged to the budget before or as it is done: a step stands for 64 bytes of text a function reads, copies, builds
//! or parses, and for each place walked (`Budget`, `rules::UNITS_PER_STEP`). These two functions do work their charge does not count.

use diacraft_calc::{EvalCtx, EvalOptions, Evaluator, Value};

use crate::probe;

/// The steps the probe formula took, and what it gave.
fn steps_of(formula: &str) -> (u64, Value) {
    let (doc, at) = probe(|s| s, formula);
    let mut ctx = EvalCtx::new(EvalOptions::default(), Default::default());
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let v = ev.evaluate(&at);
    (ev.stats().steps, v)
}

/// `SUBSTITUTE` charges its arguments but not what it builds: a call that turns 1,024 letters into 1,047,552 bytes cost under 200 steps, about 80 times
/// fewer than the bytes ask. `REPLACE`, `REPT` and `&` charge what they build.
#[test]
fn substitute_charges_the_text_it_builds() {
    let (steps, v) = steps_of("SUBSTITUTE(REPT(\"a\", 1024), \"a\", REPT(\"b\", 1023))");
    let Value::Text(t) = &v else { panic!("SUBSTITUTE gave {v:?}") };
    assert_eq!(t.len(), 1024 * 1023);
    assert!(steps >= (1024 * 1023 / 64) as u64, "{steps} steps for {} bytes built", t.len());
}

/// A fraction picture with five `#` after the slash finds its fraction by an accelerated Stern-Brocot walk of logarithmic depth, so no step is charged
/// for denominators tried: `FORMAT` charges the picture and the text it gives, and the call stays a few steps.
#[test]
fn a_fraction_picture_charges_the_denominators_it_tries() {
    let (steps, v) = steps_of("FORMAT(0.123456789, \"#/#####\")");
    let Value::Text(t) = &v else { panic!("FORMAT gave {v:?}") };
    assert!(t.contains('/'), "a fraction: {t}");
    assert!(steps < 100, "{steps} steps for the bounded fraction search");
}
