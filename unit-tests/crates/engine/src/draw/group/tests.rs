use super::*;

/// A page holding one group, `ID` 1, with `members` boxes in it, and a pin that is not at its local pin: every member is written when it is
/// taken apart.
fn document_with_a_group_of(members: u32) -> Document {
    let number = |text: &str| Cell::constant(diacraft_doc::Value::from_text(text));
    let boxed = |id: u32| {
        let mut shape = Shape::new(id);
        let mut sheet = Sheet::default();
        for (name, value) in [("PinX", "1"), ("PinY", "1"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")] {
            sheet.cells.insert(CellName::new(name), number(value));
        }
        shape.sheet = Arc::new(sheet);
        Arc::new(shape)
    };
    let mut group = Shape::new(1);
    let mut sheet = Sheet::default();
    for (name, value) in [("PinX", "50"), ("PinY", "50"), ("Width", "100"), ("Height", "100"), ("LocPinX", "0"), ("LocPinY", "0")] {
        sheet.cells.insert(CellName::new(name), number(value));
    }
    group.sheet = Arc::new(sheet);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec((0..members).map(|i| boxed(i + 2)).collect());
    let mut doc = Document::new_blank();
    if let Some(page) = super::super::page_mut(&mut doc, 1) {
        page.shapes = ShapeList::from_vec(vec![Arc::new(group)]);
    }
    doc
}

/// The count of work an ungroup of a group of `members` does in the steps that pair a member with the cells written under it.
fn work_of_ungrouping(members: u32) -> usize {
    let mut doc = document_with_a_group_of(members);
    crate::tally::draw::reset();
    let taken = ungroup_shapes(&mut doc, 1, &[1]).unwrap();
    assert_eq!(taken.members.len(), usize::try_from(members).unwrap());
    crate::tally::draw::group_steps()
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the work counts of 1,000 and 4,000 members are exact in f64")]
fn the_work_of_an_ungroup_grows_with_the_members_and_not_with_their_square() {
    // Each member is handled a fixed number of times (found, paired with its cells, named as changed): four times the members is about four
    // times the work. A search of the written cells for each member would make it sixteen.
    let (small, large) = (work_of_ungrouping(1_000), work_of_ungrouping(4_000));
    assert!(small >= 2_000, "the counter counts: {small}");
    let ratio = large as f64 / small as f64;
    assert!((3.5..4.5).contains(&ratio), "{small} for 1,000 members and {large} for 4,000: a ratio of {ratio}");
}

#[test]
fn the_cells_to_work_out_after_a_hundred_thousand_members_are_listed_in_one_pass() {
    // Three cells written under each of 100,000 members: a search of the written cells for each member is 3e10 steps, which takes minutes; the
    // pass takes a fraction of a second, and counts one step for each member and each cell.
    let members = 100_000_u32;
    let doc = document_with_a_group_of(members);
    let shapes: Vec<(u32, ShapeRef)> = (0..members).map(|k| (k + 2, ShapeRef { owner: Owner::Page(1), path: vec![0, k] })).collect();
    let written: Vec<Vec<&'static str>> = (0..members).map(|_| vec!["PinX", "PinY", "Angle"]).collect();
    crate::tally::draw::reset();
    let cells = reparent_changes(&doc, &shapes, &written);
    assert_eq!(crate::tally::draw::group_steps(), 4 * usize::try_from(members).unwrap());
    assert_eq!(cells.len(), (POSE_CELLS.len() + 3) * usize::try_from(members).unwrap());
}

#[test]
fn an_ungroup_past_the_cap_on_members_is_refused_in_words_before_any_is_handled() {
    let mut doc = document_with_a_group_of(u32::try_from(MAX_UNGROUP_MEMBERS).unwrap() + 1);
    let before = doc.clone();
    crate::tally::draw::reset();
    let problem = ungroup_shapes(&mut doc, 1, &[1]).unwrap_err();
    assert!(!problem.bad_params && problem.message.contains("at most 50000 members") && problem.message.contains("50001"), "{problem:?}");
    assert_eq!(doc, before);
    assert_eq!(crate::tally::draw::group_steps(), 0, "nothing was handled");
}
