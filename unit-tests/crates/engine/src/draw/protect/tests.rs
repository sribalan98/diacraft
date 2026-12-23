use super::*;

/// A look at a group that runs out of budget before it has looked at every member refuses in words, not passing: a locked member past the budget is not missed.
#[test]
fn a_delete_look_that_runs_out_of_budget_refuses_in_words() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(
                ShapeBuilder::new(1)
                    .group()
                    .child(ShapeBuilder::new(2).cell("LockDelete", "1"))
                    .child(ShapeBuilder::new(3))
                    .child(ShapeBuilder::new(4)),
            ),
        )
        .build();
    let too_many = "too many shapes to check for shapes locked against deletion";
    let refused = refuse_deleting_locked_within(&doc, 1, &[1], 1).expect_err("a look past its budget refused");
    assert_eq!(refused.message, too_many);
    let refused = refuse_deleting_locked_within(&doc, 1, &[1], 10).expect_err("the locked member is named");
    assert!(refused.message.contains("is locked against deletion, so it was not deleted"), "{}", refused.message);
    assert!(refused.message.contains("Sheet.2"), "{}", refused.message);
    let mut budget = 1;
    let reader = Reader::new(&doc);
    let at = ShapeRef { owner: diacraft_doc::Owner::Page(1), path: vec![0] };
    let refused = locked_member(&doc, &reader, &at, &mut budget).expect_err("a member look past its budget refused");
    assert_eq!(refused.message, too_many);
}

/// The words name the shape and why; several are named five at most and the rest counted.
#[test]
fn the_words_name_each_shape_and_why_it_was_passed_over() {
    let one = Passed { id: 4, name: "Sheet.4".to_owned(), why: Why::Own(Lock::Delete) };
    assert_eq!(passed_words(std::slice::from_ref(&one), "deleted").unwrap(), "Sheet.4 is locked against deletion, so it was not deleted");
    let held = Passed { id: 2, name: "Group.2".to_owned(), why: Why::Holds { member: "Sheet.3".to_owned(), lock: Lock::Delete } };
    assert_eq!(passed_words(&[held], "deleted").unwrap(), "Group.2 holds Sheet.3, which is locked against deletion, so it was not deleted");
    let member = Passed { id: 3, name: "Sheet.3".to_owned(), why: Why::InGroup { group: "Group.2".to_owned() } };
    assert_eq!(
        passed_words(&[member], "deleted").unwrap(),
        "Sheet.3 is in Group.2, which is locked against changes to its members, so it was not deleted"
    );
    assert_eq!(passed_words(&[], "deleted"), None);
    let many: Vec<Passed> = (1..=7).map(|id| Passed { id, name: format!("Sheet.{id}"), why: Why::Own(Lock::Format) }).collect();
    let words = passed_words(&many, "formatted").unwrap();
    assert!(words.starts_with("7 shapes were not formatted, as their locks say: Sheet.1 (is locked against formatting)"), "{words}");
    assert!(words.ends_with("Sheet.5 (is locked against formatting), and 2 more"), "{words}");
}
