use super::super::tests::{formula_of, used};
use super::super::{Operator, read};
use super::*;

#[test]
fn the_bounds_of_between_and_not_between_are_numbers_in_the_formula_and_any_operand_may_be_written_there() {
    let bound = |row: &str, number: &str| Refer { refer: format!("User.{row}"), numeric: true, inline: Some(number.to_owned()) };
    for operator in [Operator::Between, Operator::NotBetween] {
        let rules = [Used { value: 1, operator, first: bound("visDGField0", "30"), second: bound("visDGField1", "59") }];
        let text = master_formula("User.visDGField2", &rules);
        assert!(!text.contains("visDGField0") && !text.contains("visDGField1"), "no reference to a bound's row: {text}");
        let chain = read(&formula_of(&text), |_| None).expect("read with no row at all");
        let held = &chain.rules[1];
        assert_eq!(held.operator, operator, "{text}");
        assert_eq!((held.first.as_ref().map(|o| o.text.as_str()), held.second.as_ref().map(|o| o.text.as_str())), (Some("30"), Some("59")), "{text}");
    }
    // A number and a text written in the formula are operands as a row's are, and both forms of contains are read.
    let chain = read(&formula_of("IF(STRSAME(User.f,\"On\"),0,IF(User.f>=60,1,-1))"), |_| None).expect("a chain");
    assert_eq!((chain.rules[0].operator, chain.rules[0].first.as_ref().map(|o| o.text.as_str())), (Operator::Equals, Some("On")));
    assert_eq!((chain.rules[1].operator, chain.rules[1].first.as_ref().map(|o| o.text.as_str())), (Operator::GreaterThanOrEqualTo, Some("60")));
    for (text, operator) in [
        ("IF(NOT(ISERRVALUE(FIND(\"f\",User.f))),0,-1)", Operator::Contains),
        ("IF(NOT(ISERROR(FIND(\"f\",User.f))),0,-1)", Operator::Contains),
        ("IF(ISERRVALUE(FIND(\"x\",User.f)),0,-1)", Operator::DoesNotContain),
        ("IF(ISERROR(FIND(\"x\",User.f)),0,-1)", Operator::DoesNotContain),
    ] {
        let chain = read(&formula_of(text), |_| None).expect("read");
        assert_eq!(chain.rules[0].operator, operator, "{text}");
    }
    assert!(master_formula("User.f", &[used(0, Operator::Contains, "a", "a", false)]).contains("NOT(ISERRVALUE(FIND("));
}
