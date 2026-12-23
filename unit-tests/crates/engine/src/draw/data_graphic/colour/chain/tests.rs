use diacraft_formula::MAX_SOURCE_BYTES;

use super::*;
use crate::draw::data_graphic::definition::{MAX_ASSIGNMENTS, MAX_ITEMS, MAX_VALUE_CHARS};

/// `count` tests and colours, the `n`th testing the number `n`.
fn parts(count: usize) -> Vec<(String, String)> {
    (0..count).map(|n| (format!("User.A={n}"), format!("RGB({},0,0)", n % 256))).collect()
}

/// Every formula of the chain, the first first.
fn formulas(chain: &Chain) -> impl Iterator<Item = &str> {
    std::iter::once(chain.formula.as_str()).chain(chain.more.iter().map(|(_, formula)| formula.as_str()))
}

#[test]
fn as_many_rows_as_one_formula_holds_stay_one_formula() {
    let chain = join(&parts(MAX_TESTS), "RGB(1,2,3)", "DiaCraftDgMoreFill");
    let mut wanted = "RGB(1,2,3)".to_owned();
    for (test, colour) in parts(MAX_TESTS).into_iter().rev() {
        wanted = format!("IF({test},{colour},{wanted})");
    }
    assert_eq!(chain.formula, wanted);
    assert_eq!(chain.more, []);
}

#[test]
fn every_formula_of_a_chain_of_all_the_rows_of_all_the_items_reads_and_goes_on_in_the_next() {
    let chain = join(&parts(MAX_ASSIGNMENTS * MAX_ITEMS), "RGB(1,2,3)", "DiaCraftDgMoreFill");
    assert_eq!(chain.more.len(), (MAX_ASSIGNMENTS * MAX_ITEMS) / MAX_TESTS - 1);
    for formula in formulas(&chain) {
        assert!(diacraft_formula::parse(formula).ast.is_ok(), "{}", &formula[..60]);
    }
    assert!(chain.formula.contains("User.DiaCraftDgMoreFill2)"), "the first goes on in row 2");
    let last = format!("DiaCraftDgMoreFill{}", chain.more.len() + 1);
    let (_, end) = chain.more.iter().find(|(name, _)| *name == last).expect("the last row");
    assert!(end.contains("RGB(1,2,3))"), "the last ends in what the shape had");
}

#[test]
fn a_chain_of_the_longest_values_an_item_holds_stays_within_the_longest_formula() {
    let value = "\"".repeat(MAX_VALUE_CHARS);
    let long =
        (0..MAX_TESTS * 2).map(|_| (format!("STRSAME(Prop.A,{})", crate::draw::data_graphic::icon_rule::words(&value)), "RGB(0,0,0)".to_owned()));
    let chain = join(&long.collect::<Vec<_>>(), "RGB(1,2,3)", "DiaCraftDgMoreFill");
    for formula in formulas(&chain) {
        assert!(formula.len() <= MAX_SOURCE_BYTES);
        assert!(diacraft_formula::parse(formula).ast.is_ok());
    }
}

#[test]
fn a_long_formula_of_the_shape_itself_has_a_row_of_its_own() {
    let old = format!("\"{}\"", "x".repeat(MAX_SOURCE_BYTES - 2));
    let chain = join(&parts(3), &old, "DiaCraftDgMoreText0Part");
    assert_eq!(chain.more, [("DiaCraftDgMoreText0Part2".to_owned(), old)]);
    assert!(chain.formula.ends_with("User.DiaCraftDgMoreText0Part2)))"), "{}", chain.formula);
}
