use super::*;

fn to_nine() -> HashMap<u32, u32> {
    [(1, 9)].into_iter().collect()
}

#[test]
fn a_member_list_names_the_new_shape_and_nothing_else_does() {
    let source =
        "SUM(DEPENDSON(1,Sheet.1!SheetRef(),Sheet.2!SheetRef()),DEPENDSON(6,Sheet.1!SheetRef()),DEPENDSON(2,Sheet.3!SheetRef(),Sheet.1!SheetRef()))";
    let rewritten = rewrite_members(source, &to_nine()).unwrap();
    assert_eq!(
        rewritten,
        "SUM(DEPENDSON(1,Sheet.9!SheetRef(),Sheet.2!SheetRef()),DEPENDSON(6,Sheet.1!SheetRef()),DEPENDSON(2,Sheet.3!SheetRef(),Sheet.9!SheetRef()))",
        "kinds 1 and 2 name the new shape, a callout's tie (6) is left"
    );
}

#[test]
fn a_tie_that_is_not_a_member_list_a_formula_that_names_nobody_and_text_that_is_not_a_call_are_left_alone() {
    assert_eq!(rewrite_members("SUM(DEPENDSON(4,Sheet.1!SheetRef()))", &to_nine()), None, "kind 4 is the shape's own place");
    assert_eq!(rewrite_members("SUM(DEPENDSON(1,Sheet.2!SheetRef()))", &to_nine()), None, "it names another shape");
    assert_eq!(rewrite_members("Sheet.1!PinX", &to_nine()), None, "no tie at all");
    assert_eq!(rewrite_members("", &to_nine()), None);
    assert_eq!(rewrite_members("SUM(DEPENDSON(,Sheet.1!SheetRef()))", &to_nine()), None, "a call with no kind");
}

#[test]
fn the_calls_are_found_in_any_case_and_with_blanks_before_the_kind() {
    let source = "SUM(dependson( 1,Sheet.1!SheetRef()),DependsOn(2 ,Sheet.1!SheetRef()))";
    assert_eq!(rewrite_members(source, &to_nine()).unwrap(), "SUM(dependson( 1,Sheet.9!SheetRef()),DependsOn(2 ,Sheet.9!SheetRef()))");
}
