use serde_json::json;

use super::super::{MAX_MASTERS, apply_quick, parse, tests::listed};
use super::*;

#[test]
fn what_a_stencil_offers_is_its_first_four_quick_shapes_that_are_not_connectors_or_its_first_four_masters() {
    let mut list = parse(&json!({"stencils": [json!({"id": "s", "name": "S", "builtin": true, "masters": [
        {"id": "1", "name": "One"}, {"id": "2", "name": "Two", "one_d": true, "height": 0.0}, {"id": "3", "name": "Three"}, {"id": "4", "name": "Four"},
        {"id": "5", "name": "Five"}, {"id": "6", "name": "Six"}, {"id": "7", "name": "Seven"}]})]}));
    let names = |l: &[StencilInfo]| l[0].offer().into_iter().map(|m| m.name.clone()).collect::<Vec<_>>();
    // Nothing set: the first four that are not connectors.
    assert_eq!(names(&list), ["One", "Three", "Four", "Five"]);
    // A group of three: the Quick Shapes that are not connectors, which may be fewer than four (the strip is not filled from the rest).
    list[0].quick = 3;
    assert_eq!(names(&list), ["One", "Three"]);
    // A group that holds only a connector offers the stencil's own first four.
    list[0].masters.swap(0, 1);
    list[0].quick = 2;
    assert_eq!(names(&list), ["One"], "the connector in the group is not offered, and nothing is added from the rest");
    list[0].quick = 1;
    assert_eq!(names(&list), ["One", "Three", "Four", "Five"], "a group of a connector alone is no group");
}

#[test]
fn a_hostile_group_costs_one_pass_and_is_capped() {
    let masters: Vec<(String, String)> = (0..3_000).map(|i| (i.to_string(), format!("M{i}"))).collect();
    let refs: Vec<(&str, &str)> = masters.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let mut list = parse(&json!({"stencils": [listed("big", "Big", &refs, true)]}));
    // A group naming the same master over and over, and masters that are not there.
    let ids: Vec<serde_json::Value> =
        (0..50_000).map(|i| json!({"id": if i % 2 == 0 { "7".to_owned() } else { format!("x{i}") }, "name": "N"})).collect();
    let answer = json!({"stencils": [{"stencil": "big", "name": "Big", "builtin": false, "customized": true, "masters": ids}]});
    let quick = apply_quick(&mut list, &answer).unwrap();
    assert_eq!(list[0].quick, 1);
    assert_eq!(list[0].masters.len(), MAX_MASTERS, "the list is as long as it was");
    assert!(quick.masters.len() <= MAX_MASTERS);
    assert_eq!(list[0].masters[0].id, "7");
}
