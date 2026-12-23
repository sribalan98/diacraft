use super::*;

use super::super::tests::{HUGE, page_of_kinds, read_with};

use crate::model::decode::fragment_scope;

use crate::model::MemBlobs;

#[test]
fn a_unit_that_leaves_a_note_a_blob_charge_or_a_record_beside_it_is_no_unit_to_share() {
    // Each of the three is enough, on its own, to make a unit's reading differ from the reading of an equal one.
    let before = Footprint { notes: 2, blobs: 100, keyed: (3, 4) };
    assert_eq!(before, Footprint { notes: 2, blobs: 100, keyed: (3, 4) });
    assert_ne!(before, Footprint { notes: 3, ..before }, "a note");
    assert_ne!(before, Footprint { blobs: 101, ..before }, "a blob that was charged");
    assert_ne!(before, Footprint { keyed: (4, 4), ..before }, "a record kept");
    assert_ne!(before, Footprint { keyed: (3, 5), ..before }, "a key seen");
    // And the decode's own footprint moves with what it holds.
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let dec = Dec::new(&mut budget, &mut notes, &blobs);
    let start = dec.footprint();
    dec.budget.charge_blob(7).unwrap();
    assert_eq!(dec.footprint(), Footprint { blobs: start.blobs + 7, ..start });
    dec.notes.push(DecodeNote::PartLost { name: "x".to_owned() });
    assert_eq!(dec.footprint(), Footprint { blobs: start.blobs + 7, notes: start.notes + 1, ..start });
}

/// A part as bytes: a root of `children` children that each hold `inside` empty elements (that many items and one more).
fn part_of(children: usize, inside: usize) -> Vec<u8> {
    let mut text = String::from("<page>");
    for _ in 0..children {
        text.push_str("<shape>");
        for _ in 0..inside {
            text.push_str("<x/>");
        }
        text.push_str("</shape>");
    }
    text.push_str("</page>");
    text.into_bytes()
}

/// What reading the part's children one at a time, at the limits of a stream, ends in.
fn read_as_stream(bytes: &[u8]) -> Result<u64, CodecError> {
    let limits = stream_limits();
    let text = XmlText::new(bytes).map_err(|e| xml_error("page", &e))?;
    let (mut pull, _) = text.pull(&limits, ParseOptions::default()).map_err(|e| xml_error("page", &e))?;
    let mut children = 0u64;
    while pull.next_child().map_err(|e| xml_error("page", &e))?.is_some() {
        children += 1;
    }
    Ok(children)
}

#[test]
fn a_part_read_as_a_stream_is_held_to_the_items_the_format_allows_a_part_in_all_though_each_child_is_small() {
    // 12,000,000 items in all is the format's limit (6.1): a part of a few thousand children of a few thousand items each is read, and one item more is refused, in
    // the words of the part and not of a child.
    assert_eq!(u64::try_from(stream_limits().max_document_nodes), Ok(FORMAT_PART_ITEMS));
    // The root, then 300 shapes of 40,000 elements and the shape: 12,000,301 items is over by 301, so that 299 shapes are the most the limit allows.
    assert_eq!(read_as_stream(&part_of(299, 40_000)), Ok(299));
    let refused = read_as_stream(&part_of(300, 40_000));
    assert_eq!(refused, Err(CodecError::Limit { what: "XML items in one part", max: FORMAT_PART_ITEMS }), "{refused:?}");
}

/// The scope inside `root`, in a part that declares our namespace on it.
fn scope_of(root: &El) -> Scope<Ours> {
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    fragment_scope(&mut dec, root).expect("a scope")
}

/// A flat call of `args` arguments and one more: that many nodes and a few.
fn flat_call(args: usize) -> String {
    format!("SUM({}1)", "1,".repeat(args))
}

#[test]
fn a_formula_past_the_formula_crates_cap_is_the_budgets_refusal_only_when_the_budget_could_not_have_paid_for_the_crates_cap() {
    let text = flat_call(diacraft_formula::MAX_NODES);
    let blobs = MemBlobs::new();
    let cap = FORMULA_MAX_NODES * FORMULA_NODE_BYTES;
    // Exactly what the crate's most nodes cost: the budget could have paid for them, so the refusal is the formula's own and the text is kept as it is.
    let (mut budget, mut notes) = (Budget::new(HUGE, cap, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    assert!(matches!(dec.formula(&text, false), Ok(FormulaSlot::Local(_))));
    // A node's cost less: the budget's.
    let (mut budget, mut notes) = (Budget::new(HUGE, cap - FORMULA_NODE_BYTES, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    assert!(matches!(dec.formula(&text, false), Err(CodecError::Limit { what: "bytes of the model in memory", .. })));
}

#[test]
fn a_formula_the_budget_cannot_afford_is_refused_with_the_most_the_budget_was_made_with_and_not_what_was_left() {
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, 50_000, HUGE), Vec::new());
    budget.charge_bytes(49_000).expect("most of it spent");
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    let out = dec.formula(&flat_call(100), false);
    assert!(matches!(out, Err(CodecError::Limit { what: "bytes of the model in memory", max: 50_000 })), "{out:?}");
}

#[test]
fn a_part_holds_the_most_shapes_the_model_does_and_no_more() {
    let shape = El { name: "d:shape".to_owned(), attrs: vec![("id".to_owned(), "1".to_owned())], children: Vec::new() };
    let sc = scope_of(&shape);
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    dec.shapes = MAX_SHAPES_PER_PAGE - 1;
    assert!(dec.shape(&shape, &sc, 1).is_ok(), "the last shape the model allows");
    assert!(matches!(dec.shape(&shape, &sc, 1), Err(CodecError::Limit { what: "shapes in a part", .. })));
    assert!(matches!(dec.shape(&shape, &sc, 1), Err(CodecError::Limit { what: "shapes in a part", .. })));
    // And the depth: the 200th level is the last. A part begins its count of shapes again.
    dec.begin_part("page");
    assert_eq!(dec.shapes, 0);
    assert!(dec.shape(&shape, &sc, MAX_SHAPE_DEPTH).is_ok());
    assert!(matches!(dec.shape(&shape, &sc, MAX_SHAPE_DEPTH + 1), Err(CodecError::Limit { what: "levels of nested shapes", .. })));
    assert_eq!(dec.part(), "page");
}

/// A long field is an element with an attribute and a text node: each costs what it is, and the budget refuses the part one item short.
#[test]
fn a_long_field_child_is_charged_as_an_element_with_its_attributes_and_its_text() {
    let long = |text: &str| El { name: "d:s".to_owned(), attrs: vec![("n".to_owned(), "x".to_owned())], children: vec![Node::Text(text.to_owned())] };
    let e = El { name: "d:shape".to_owned(), attrs: Vec::new(), children: vec![Node::El(long("ab")), Node::El(long("cd")), Node::El(long("ef"))] };
    let sc = scope_of(&e);
    let blobs = MemBlobs::new();
    // The element: 1. Each long child, its element and its attribute 2 and its one text node 1: 3.
    for (items, charged) in [(10u64, true), (9, false)] {
        let (mut budget, mut notes) = (Budget::new(items, HUGE, HUGE), Vec::new());
        let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
        assert_eq!(dec.fields(&e, &sc, |_, _, _| Ok(true)).is_ok(), charged, "{items} items");
    }
}

#[test]
fn the_attributes_one_element_left_that_nobody_took_are_counted_and_not_given_to_the_next() {
    let element = |name: &str, attr: &str| El { name: name.to_owned(), attrs: vec![(attr.to_owned(), "1".to_owned())], children: Vec::new() };
    let (first, second) = (element("d:a", "future"), element("d:b", "id"));
    let sc = scope_of(&first);
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    dec.fields(&first, &sc, |_, n, _| Ok(n == "id")).expect("the first element");
    dec.fields(&second, &sc, |_, n, _| Ok(n == "id")).expect("the second element");
    assert_eq!(dec.unknown, 1, "the first's attribute is counted when the next element is read");
    assert_eq!(dec.native_attrs(&sc).expect("native attributes").iter().count(), 0, "and is not the second's");
}

#[test]
fn units_whose_keys_collide_are_told_apart_by_their_streams_and_the_equal_ones_are_still_shared() {
    // A hasher whose keys every unit shares (what a target without a secret for its hasher can be made to give): three kinds of sheet, each twelve times, and one
    // kind of section for each, all under one key. No shape is given another's sheet, and what is the same is the same copy, at the price it has when keys differ.
    let tree = page_of_kinds(3, 36);
    let (kept, bytes, items) = read_with(Share::new(Sharing::Keep), &tree);
    let (collided, collided_bytes, collided_items) = read_with(Share::colliding(Sharing::Keep), &tree);
    assert_eq!(collided, kept, "the same page");
    assert_eq!((collided_bytes, collided_items), (bytes, items), "at the same price");
    for i in 0..36 {
        let (a, b) = (collided.shapes.get(i).unwrap(), collided.shapes.get(i % 3).unwrap());
        assert!(Arc::ptr_eq(&a.sheet, &b.sheet), "shape {i} has the copy of its kind");
        assert_eq!(a.sheet.cells.get("PinX").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()), Some((i % 3).to_string()), "shape {i}");
    }
    assert!(!Arc::ptr_eq(&collided.shapes.get(0).unwrap().sheet, &collided.shapes.get(1).unwrap().sheet));
}

#[test]
fn more_different_units_under_one_key_than_a_key_holds_are_decoded_as_they_are_and_none_is_given_another_s_copy() {
    // Twelve kinds, past what one key holds: the ones that were entered are shared, and the others are each their own, and every shape has its own kind's sheet.
    let tree = page_of_kinds(12, 48);
    let (plain, ..) = read_with(Share::new(Sharing::Off), &tree);
    for mode in [Sharing::Keep, Sharing::Count] {
        let (page, ..) = read_with(Share::colliding(mode), &tree);
        if mode == Sharing::Keep {
            assert_eq!(page, plain, "{mode:?}: the page is the page");
        }
    }
    let (page, ..) = read_with(Share::colliding(Sharing::Keep), &tree);
    for i in 0..48 {
        let shape = page.shapes.get(i).unwrap();
        assert_eq!(
            shape.sheet.cells.get("PinX").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()),
            Some((i % 12).to_string()),
            "shape {i}"
        );
    }
}
