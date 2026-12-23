use std::cell::Cell;

use super::Expression;

#[test]
fn an_expression_of_many_names_is_gone_through_without_holding_each_name_against_all_the_others() {
    // 2,000 names, each called twice: the second call of a name, in small letters, is the same name.
    let calls: Vec<String> = (0..2000).map(|i| format!("N{i}(n{i}())")).collect();
    let text = format!("MAX({})", calls.join(","));
    let compared = Cell::new(0);
    let names = Expression::parse(&text).names_met(&compared);
    assert_eq!(names.len(), 2001, "MAX and each name once");
    assert!(compared.get() <= 2 * 4001, "{} comparisons for 4,001 calls", compared.get());
}
