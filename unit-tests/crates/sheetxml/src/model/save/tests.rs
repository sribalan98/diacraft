use super::*;

/// The caps of a save check that holds `held_back` bytes of the model's pool back.
fn holding(held_back: u64) -> SaveCaps {
    SaveCaps { held_back, ..SaveCaps::open() }
}

#[test]
fn an_xml_part_is_held_to_the_least_of_what_the_limits_say_of_an_entry_and_what_the_budget_is_sized_for() {
    let with = |max_part_bytes: u64| Limits { max_part_bytes, ..Limits::default() };
    assert_eq!(part_cap(&with(1_000)), 1_000);
    assert_eq!(part_cap(&with(OPEN_PART_BYTES)), OPEN_PART_BYTES);
    assert_eq!(part_cap(&with(OPEN_PART_BYTES + 1)), OPEN_PART_BYTES);
    assert_eq!(part_cap(&with(u64::MAX)), OPEN_PART_BYTES);
    assert_eq!(part_cap(&Limits::default()), OPEN_PART_BYTES, "the container's 256 MiB is more than a part of XML may be");
}

#[test]
fn the_items_of_a_tree_are_what_the_address_space_has_left_beside_the_model_a_save_holds_and_never_more_than_an_open_reads() {
    use super::super::cost::{BASE_BYTES, TREE_ITEM_BYTES};
    // A drawing that holds nothing may have the items of an open.
    assert_eq!(save_tree_items(0), OPEN_TREE_ITEMS);
    // As the model grows the items come down, by what the model takes, and together they are within the address space less its twentieth.
    let at = |held: u64| (held, save_tree_items(held));
    for (held, items) in [at(super::super::OPEN_MODEL_BYTES), at(1 << 30), at(super::super::EDIT_MODEL_BYTES)] {
        assert!(items >= 1_000_000, "{held}: {items} items");
        let sum = held + items * TREE_ITEM_BYTES + SECTION_STREAM_BYTES + OPEN_PART_BYTES + OPEN_BLOB_BYTES + BASE_BYTES;
        assert!(sum <= ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20, "{held}: {sum}");
    }
    // The most a drawing is saved at (1.5 GiB) still leaves room for the items of an open; past it, the items come down, by what the model takes.
    assert_eq!(save_tree_items(1 << 30), OPEN_TREE_ITEMS, "a gibibyte of model leaves room for the items of an open");
    assert_eq!(save_tree_items(super::super::EDIT_MODEL_BYTES), OPEN_TREE_ITEMS, "so does the most an edit leaves");
    let more = super::super::EDIT_MODEL_BYTES + (256 << 20);
    assert!(save_tree_items(more) < OPEN_TREE_ITEMS && save_tree_items(more) < save_tree_items(1 << 30), "a larger model, fewer items");
    // And one byte more of model, or past the address space, is never a negative room.
    assert_eq!(save_tree_items(u64::MAX), 0);
    // What a save holds a drawing to is 1.6 times the pool an open has (1.5 GiB of 960 MiB), at the limits of an open.
    assert_eq!(held_most(&Limits { max_package_bytes: super::super::OPEN_PACKAGE_BYTES, ..Limits::default() }), super::super::EDIT_MODEL_BYTES);
    assert_eq!(held_most(&Limits { max_package_bytes: 0, ..Limits::default() }), 0);
}

#[test]
fn the_check_of_what_a_save_holds_gives_what_is_held_and_refuses_what_is_past_what_a_save_holds_to() {
    use diacraft_doc::{Page, Shape, ShapeList};
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec((0..5).map(|i| std::sync::Arc::new(Shape::new(i))).collect());
    doc.pages.push(std::sync::Arc::new(page));
    let limits = Limits { max_package_bytes: super::super::OPEN_PACKAGE_BYTES, ..Limits::default() };
    let held = held_bytes_of([&doc], u64::MAX);
    assert!(held > 0);
    assert_eq!(check_held(&doc, &limits), Ok(held), "what is held, from which the items of the trees are derived");
    // Past the figure it is refused, in words, with the figure.
    let tight = Limits { max_package_bytes: 1, ..Limits::default() };
    assert_eq!(check_held(&doc, &tight), Err(CodecError::Limit { what: "bytes of the model in memory", max: held_most(&tight) }));
}

#[test]
fn the_saves_guard_counts_copies_as_the_edits_guard_does_so_that_what_an_edit_admits_the_guard_lets_by() {
    // An edit is refused past `EDIT_MODEL_BYTES` of the model as it is held (`held_bytes_of`). The save's guard is the same count and, at the limits of an
    // open, the same figure: not the floor of what an open is charged, which counts equal sheets that are apart once.
    use diacraft_doc::{Page, Shape, ShapeList, Sheet};
    assert_eq!(held_most(&crate::model::open_limits()), super::super::EDIT_MODEL_BYTES);
    let mut sheet = Sheet::default();
    sheet.cells.insert(diacraft_doc::CellName::new("PinX"), diacraft_doc::Cell::new());
    let shapes = (1..=50).map(|i| std::sync::Arc::new(Shape { sheet: std::sync::Arc::new(sheet.clone()), ..Shape::new(i) }));
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(shapes.collect());
    let mut doc = Document::empty();
    doc.pages.push(std::sync::Arc::new(page));
    let (held, floor) = (held_bytes_of([&doc], u64::MAX), held_bytes(&doc));
    assert!(floor * 2 < held, "{floor} against {held}");
    // The least package whose figure takes the drawing as it is held, and the one below it.
    let at = |package: u64| Limits { max_package_bytes: package, ..Limits::default() };
    let package = (1..=held).find(|p| held_most(&at(*p)) >= held).unwrap();
    assert_eq!(check_held(&doc, &at(package)), Ok(held), "as much as is held is saved");
    let below = at(package - 1);
    assert!(floor <= held_most(&below), "the floor would have let it by: {floor} against {}", held_most(&below));
    assert_eq!(check_held(&doc, &below), Err(CodecError::Limit { what: "bytes of the model in memory", max: held_most(&below) }));
}

#[test]
fn a_part_may_have_the_items_the_reader_takes_or_what_the_model_leaves_room_for_whichever_is_less() {
    let limits = |max_nodes: usize| {
        let mut l = Limits::default();
        l.xml.max_nodes = max_nodes;
        l
    };
    // A small model leaves room for what the reader takes, and a reader that takes less is the less.
    assert_eq!(part_items_for(&limits(1_000), 0), 1_000);
    assert_eq!(part_items_for(&limits(usize::MAX), 0), OPEN_TREE_ITEMS);
    // A model that leaves less room than the reader takes is the less, and says what the room is.
    let held = super::super::EDIT_MODEL_BYTES + (256 << 20);
    assert_eq!(part_items_for(&limits(usize::MAX), held), save_tree_items(held));
    assert!(part_items_for(&limits(usize::MAX), held) < OPEN_TREE_ITEMS);
    assert_eq!(part_items_for(&limits(10), held), 10);
}

#[test]
fn a_child_may_have_more_than_a_tree_of_an_open_up_to_what_the_address_space_leaves_room_for_beside_the_model() {
    // B1: a child of a part made as a stream is not a tree of an open: it is held to the child limit (4 million, what a part was held to before pages were
    // streams) and to what the address space has room for beside the model the save holds.
    use super::super::OPEN_ELEMENT_ITEMS;
    let limits = |max_nodes: usize| {
        let mut l = Limits::default();
        l.xml.max_nodes = max_nodes;
        l
    };
    const { assert!(OPEN_ELEMENT_ITEMS > OPEN_TREE_ITEMS) };
    // A drawing that holds nothing: the child limit, which is more than a tree.
    assert_eq!(child_items_for(&limits(usize::MAX), 0), OPEN_ELEMENT_ITEMS);
    assert_eq!(
        child_items_for(&Limits { max_package_bytes: super::super::OPEN_PACKAGE_BYTES, ..crate::model::open_limits() }, 0),
        OPEN_ELEMENT_ITEMS
    );
    // A caller that holds a tree to less than an open's holds a child to as much: the limits' own tree.
    assert_eq!(child_items_for(&limits(1_000), 0), 1_000);
    // As the model grows the room comes down, by what the model takes, to what is left beside it (and never past the address space).
    let edit = super::super::EDIT_MODEL_BYTES;
    assert_eq!(child_items_for(&limits(usize::MAX), edit), save_room_items(edit).min(OPEN_ELEMENT_ITEMS));
    assert!(child_items_for(&limits(usize::MAX), edit) >= OPEN_TREE_ITEMS, "a drawing held at the most an edit leaves still has the room of a tree");
    let more = edit + (512 << 20);
    assert!(child_items_for(&limits(usize::MAX), more) < child_items_for(&limits(usize::MAX), edit), "a larger model, a smaller child");
    assert_eq!(child_items_for(&limits(usize::MAX), u64::MAX), 0);
    // The room is the items of a tree that the address space leaves, whatever a tree of an open is.
    assert_eq!(save_tree_items(0), save_room_items(0).min(OPEN_TREE_ITEMS));
    assert!(save_room_items(0) > OPEN_ELEMENT_ITEMS, "an empty model leaves room for more than the child limit");
}

#[test]
fn a_floor_or_a_total_as_large_as_the_most_is_enough_and_one_more_is_refused_in_words() {
    assert_eq!(floor_within(10, 10), Ok(()));
    assert_eq!(floor_within(0, 0), Ok(()));
    assert_eq!(floor_within(11, 10), Err(CodecError::Limit { what: "bytes of the model in memory", max: 10 }));
    assert_eq!(items_within(10, 10), Ok(()));
    assert_eq!(items_within(0, 0), Ok(()));
    assert_eq!(items_within(11, 10), Err(CodecError::Limit { what: "items in the drawing", max: 10 }));
    assert_eq!(items_within(u64::MAX, u64::MAX), Ok(()));
}

#[test]
fn a_save_is_held_to_the_least_of_what_the_limits_of_its_open_and_the_caps_of_its_check_say() {
    let limits = crate::model::open_limits();
    let loose = SaveCaps {
        held_back: 0,
        part_bytes: u64::MAX,
        package_bytes: u64::MAX,
        blob_bytes: u64::MAX,
        items: u64::MAX,
        part_items: u64::MAX,
        child_items: u64::MAX,
        document_items: u64::MAX,
        parts: u64::MAX,
    };
    let run = save_caps(&limits, 0, &loose);
    assert_eq!(
        (run.package.max_part_bytes, run.package.max_package_bytes, run.package.max_parts),
        (limits.max_part_bytes, limits.max_package_bytes, limits.max_parts)
    );
    assert_eq!((run.items, run.part_bytes, run.document_items), (Budget::for_open(&limits).items, part_cap(&limits), part_items_for(&limits, 0)));
    assert_eq!((run.child_items, run.part_items), (u64::MAX, FORMAT_PART_ITEMS), "a child's items are cut by what the save has room for, later");
    let tight = SaveCaps { part_bytes: 10, package_bytes: 20, items: 30, part_items: 40, child_items: 50, document_items: 60, parts: 7, ..loose };
    let run = save_caps(&limits, 0, &tight);
    assert_eq!((run.package.max_part_bytes, run.package.max_package_bytes, run.package.max_parts), (10, 20, 7));
    assert_eq!((run.items, run.part_bytes, run.document_items, run.child_items, run.part_items), (30, 10, 60, 50, 40));
    assert_eq!(run.part_error, ("bytes in one part as written", 10));
}

#[test]
fn the_room_a_check_says_it_leaves_is_what_it_can_still_hold_back() {
    let mut doc = Document::empty();
    let mut page = diacraft_doc::Page::new(1, "P");
    page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape::new(1)));
    doc.pages.push(std::sync::Arc::new(page));
    let caps = SaveCaps::open();
    let left = save_room_within(&doc, &caps).expect("a drawing a save writes");
    assert!(left < crate::model::OPEN_POOL_BYTES);
    assert!(save_check_within(&doc, &holding(left)).is_ok(), "all that is left can be held back");
    assert!(save_check_within(&doc, &holding(left + 1)).is_err(), "and no more");
    let held = save_room_within(&doc, &holding(1 << 20)).expect("a margin it has");
    assert_eq!(held, left - (1 << 20), "what a check holds back is not left over");
}

/// The open holds the tree of the document part beside the pages it reads, so a drawing whose document part has more items than are free (100 styles of 1,500 cells of their own: some 450,000
/// items) may grow by less than its own pool is short of: what a check says is left over is what is left with that tree held.
#[test]
fn the_room_a_check_says_it_leaves_counts_the_tree_of_a_large_document_part() {
    let mut doc = Document::empty();
    for id in 1..=100 {
        let mut sheet = diacraft_doc::Sheet::default();
        for k in 0..1_500 {
            let value = diacraft_doc::Value::from_text(&format!("{id}"));
            sheet.cells.insert(diacraft_doc::CellName::new(&format!("c{k}")), diacraft_doc::Cell::constant(value));
        }
        doc.styles.push(std::sync::Arc::new(diacraft_doc::Style { id, sheet: std::sync::Arc::new(sheet), ..diacraft_doc::Style::default() }));
    }
    let mut page = diacraft_doc::Page::new(1, "P");
    page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape::new(1)));
    doc.pages.push(std::sync::Arc::new(page));
    let left = save_room_within(&doc, &SaveCaps::open()).expect("a drawing a save writes");
    assert!(save_check_within(&doc, &holding(left)).is_ok(), "all that is left can be held back");
    assert!(save_check_within(&doc, &holding(left + 1)).is_err(), "and no more");
}
