use super::*;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

#[test]
fn a_tie_matches_only_the_whole_id() {
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(5).row_cell("User", None, RowKey::name("Timeline"), "Value", "42.25"))
                .shape(ShapeBuilder::new(6).row_cell("User", None, RowKey::name("Timeline"), "Value", "42")),
        )
        .build();
    assert_eq!(tied(&doc, 1, "Timeline", 42), vec![6], "42.25 is not 42");
    assert!(tied(&doc, 1, "Timeline", 43).is_empty());
}

#[test]
fn master_stand_ins_with_no_ids_left_are_refused_and_change_nothing() {
    let mut doc = DocBuilder::new()
        .master(7, MasterBuilder::new().shape(ShapeBuilder::new(50).child(ShapeBuilder::new(51)).child(ShapeBuilder::new(52))))
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(1).group().master(7).child(ShapeBuilder::new(60).master_shape(51)))
                .shape(ShapeBuilder::new(u32::MAX).cell("PinX", "1").cell("PinY", "1").cell("Width", "1").cell("Height", "1")),
        )
        .build();
    let before = doc.clone();
    // The member 52 has no stand-in, and there is no id left for one.
    let got = replace_members(&mut doc, 1, 1, vec![Arc::new(Shape::new(2))]);
    assert!(matches!(&got, Err(problem) if problem.message.contains("no shape ids are left")), "{got:?}");
    assert_eq!(doc, before, "a refusal changes nothing");
}

/// A calendar build keeps each member that stands for one of its master's own: each held member is found by the master shape it stands for in one lookup, so a calendar master of
/// many members among an instance of as many costs the two lists and not their product.
#[test]
#[ignore = "a timing measure"]
fn replacing_members_finds_each_held_member_without_scanning_all_of_them() {
    const MEMBERS: u32 = 40_000;
    let mut master_top = ShapeBuilder::new(500);
    let mut instance = ShapeBuilder::new(1).group().master(7);
    for k in 0..MEMBERS {
        master_top = master_top.child(ShapeBuilder::new(1_000 + k));
        instance = instance.child(ShapeBuilder::new(100_000 + k).master_shape(1_000 + k));
    }
    let mut doc = DocBuilder::new().master(7, MasterBuilder::new().shape(master_top)).page(1, PageBuilder::new().shape(instance)).build();
    let started = std::time::Instant::now();
    replace_members(&mut doc, 1, 1, Vec::new()).unwrap();
    let took = started.elapsed();
    let at = require_shape(&doc, 1, 1).unwrap();
    assert_eq!(doc.shape(&at).unwrap().children.len(), usize::try_from(MEMBERS).unwrap());
    println!("{MEMBERS} master members among {MEMBERS} held: {took:?}");
    assert!(took < std::time::Duration::from_millis(200), "replacing {MEMBERS} members of a calendar among {MEMBERS} held took {took:?}");
}
