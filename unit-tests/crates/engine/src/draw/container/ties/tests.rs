use super::*;

fn of(formula: &str) -> Ties {
    let parsed = diacraft_formula::parse(formula);
    Ties::from_expr(parsed.ast.as_ref().unwrap())
}

#[test]
fn a_list_is_put_in_the_order_given_in_its_first_call_and_the_other_calls_of_its_code_and_every_other_code_stay_as_they_were() {
    let mut ties =
        of("SUM(DEPENDSON(2,Sheet.5!SheetRef(),Sheet.6!SheetRef()),DEPENDSON(4,Sheet.3!SheetRef()),DEPENDSON(2,Sheet.7!SheetRef(),REF()))");
    assert!(ties.set_order(LIST_MEMBERS, &[7, 5, 6, 8]));
    assert_eq!(
        ties.print(),
        "SUM(DEPENDSON(2,Sheet.7!SheetRef(),Sheet.5!SheetRef(),Sheet.6!SheetRef(),Sheet.8!SheetRef(),REF()),DEPENDSON(4,Sheet.3!SheetRef()))"
    );
    assert!(!ties.set_order(LIST_MEMBERS, &[7, 5, 6, 8]), "the same order is no change");
    assert!(ties.contains(LIST_MEMBERS, 8) && !ties.contains(LIST_MEMBERS, 9), "the index is made again");
    // No call of the code yet: a new one is added, in the end.
    let mut none = of("SUM(DEPENDSON(4,Sheet.3!SheetRef()))");
    assert!(none.set_order(LIST_MEMBERS, &[1, 2]));
    assert_eq!(none.print(), "SUM(DEPENDSON(4,Sheet.3!SheetRef()),DEPENDSON(2,Sheet.1!SheetRef(),Sheet.2!SheetRef()))");
    // An empty order leaves the call empty: it still says the shape is a list.
    assert!(none.set_order(LIST_MEMBERS, &[]));
    assert_eq!(none.print(), "SUM(DEPENDSON(4,Sheet.3!SheetRef()),DEPENDSON(2))");
}

#[test]
fn the_ties_of_a_file_are_read_and_written_back_as_they_were_and_a_lost_target_is_no_member() {
    let text = "SUM(DEPENDSON(1,Sheet.5!SheetRef(),REF(),Sheet.6!SheetRef()),DEPENDSON(4,Sheet.3!SheetRef()),DEPENDSON(6,Sheet.9!SheetRef()))";
    let ties = of(text);
    assert_eq!(ties.ids(MEMBERS), [5, 6]);
    assert_eq!(ties.ids(IN_CONTAINER), [3]);
    assert_eq!(ties.ids(TARGET), [9]);
    assert_eq!(ties.count(MEMBERS), 3, "a lost target is a mark, and no shape");
    assert_eq!(ties.print(), text, "a call this code does not own is kept in its place");
    assert!(ties.is_rewritable() && ties.lists_members());
    assert_eq!(of("SUM(DEPENDSON(1))").print(), "SUM(DEPENDSON(1))");
    assert!(of("SUM(DEPENDSON(1))").lists_members(), "an empty container still says it is one");
    assert_eq!(of("DEPENDSON(1,Sheet.2!SheetRef())").ids(MEMBERS), [2]);
}

#[test]
fn a_shape_taken_out_and_put_back_is_named_once_and_the_edges_are_read_with_the_containers() {
    let mut ties = of("SUM(DEPENDSON(1,Sheet.5!SheetRef()),DEPENDSON(3),DEPENDSON(6,Sheet.5!SheetRef()),DEPENDSON(8,Sheet.2!SheetRef()))");
    assert!(ties.ids_on_edge(2) && !ties.ids_on_edge(5));
    assert!(ties.remove(MEMBERS, 5));
    assert!(!ties.remove(MEMBERS, 5));
    assert!(ties.add(MEMBERS, 5), "put back");
    assert!(!ties.add(MEMBERS, 5), "named once");
    ties.drop_emptied(&[MEMBERS]);
    assert_eq!(ties.print(), "SUM(DEPENDSON(1,Sheet.5!SheetRef()),DEPENDSON(3),DEPENDSON(6,Sheet.5!SheetRef()),DEPENDSON(8,Sheet.2!SheetRef()))");
    assert!(ties.forget_many(&[5].into_iter().collect()));
    ties.drop_emptied(&[MEMBERS]);
    assert_eq!(
        ties.print(),
        "SUM(DEPENDSON(1),DEPENDSON(3),DEPENDSON(8,Sheet.2!SheetRef()))",
        "a call a change emptied goes, the list of members and an empty call the file held stay"
    );
}

#[test]
fn a_plain_list_of_calls_is_plain_and_anything_else_in_the_formula_is_not() {
    assert!(of("SUM(DEPENDSON(1,Sheet.5!SheetRef(),REF()),DEPENDSON(4))").is_plain());
    assert!(of("DEPENDSON(1,Sheet.2!SheetRef())").is_plain());
    assert!(Ties::default().is_plain(), "no cell, no ties, nothing to lose");
    for text in [
        "Width*2",
        "IF(1,DEPENDSON(1),0)",
        "SUM(DEPENDSON(1),2)",
        "SUM(DEPENDSON(x,Sheet.1!SheetRef()))",
        "SUM(DEPENDSON(1.5))",
        "SUM(DEPENDSON(1,,Sheet.1!SheetRef()))",
    ] {
        assert!(!of(text).is_plain(), "{text}");
    }
    // The callout's reading finds the calls all the same.
    assert_eq!(of("IF(1,DEPENDSON(3,Sheet.8!SheetRef()),0)").targets(3), [8]);
}

#[test]
fn a_shape_is_named_once_by_the_index_and_taken_out_in_one_pass() {
    let mut ties = Ties::default();
    for id in 1..=20_000_u32 {
        assert!(ties.add(MEMBERS, id));
    }
    assert!(!ties.add(MEMBERS, 7), "a shape is named once");
    assert!(ties.contains(MEMBERS, 20_000) && !ties.contains(IN_CONTAINER, 1));
    crate::tally::draw::reset();
    let gone: HashSet<u32> = (1..=15_000_u32).collect();
    assert_eq!(ties.remove_many(MEMBERS, &gone), 15_000);
    assert_eq!(crate::tally::draw::marks_scanned(), 20_000, "one pass over the marks, whatever the number taken out");
    assert!(!ties.contains(MEMBERS, 15_000) && ties.contains(MEMBERS, 15_001));
    assert_eq!(ties.ids(MEMBERS).len(), 5_000);
    assert!(ties.add(MEMBERS, 1), "a shape taken out can be put back");
}

#[test]
fn forgetting_a_shape_takes_it_from_every_code_and_drop_empty_calls_leaves_the_members_call() {
    let mut ties = of("SUM(DEPENDSON(1,Sheet.5!SheetRef()),DEPENDSON(3),DEPENDSON(4,Sheet.5!SheetRef()),DEPENDSON(6,Sheet.5!SheetRef()))");
    assert!(ties.forget_many(&[5].into_iter().collect()));
    ties.drop_emptied(&[MEMBERS]);
    assert_eq!(
        ties.print(),
        "SUM(DEPENDSON(1),DEPENDSON(3))",
        "a container's list of members and an empty call the file held stay, a call a change emptied goes"
    );
    assert!(!ties.forget_many(&[5].into_iter().collect()));
}

#[test]
fn a_formula_that_names_more_than_the_most_is_read_that_far_and_refused_in_words() {
    let list = (2..20_100_u32).map(|id| format!("Sheet.{id}!SheetRef()")).collect::<Vec<_>>().join(",");
    let ties = of(&format!("SUM(DEPENDSON(1,{list}))"));
    assert!(ties.truncated && ties.named() == MAX_TIE_MARKS);
    let e = ties.check_rewritable(9).unwrap_err();
    assert!(e.message.contains("names more than 20000 shapes"), "{}", e.message);
}
