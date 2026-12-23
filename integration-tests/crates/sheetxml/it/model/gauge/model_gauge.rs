//! **What a save is held to besides the pool of its model**. A guard of an edit asks the save's check with caps of its own ([`SaveCaps`]), and compares cheap
//! figures of a drawing ([`save_figures`], [`save_growth`]) with them: the figures must never be under what the save makes of the drawing, or an edit the guard lets by is one no
//! save writes.
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellExtra, CellName, Connect, Connects, Document, ForeignData, Held, HeldGroup, Kept, Master, Media, OdfParagraph, Page, Passthrough,
    Placed, RawAttrs, RawElement, RawNode, Row, Section, Shape, ShapeList, ShapeType, Sheet, Style, Text, TextPart, Value,
};
use diacraft_sheetxml::model::{
    CodecError, MemBlobs, PartRole, SaveCaps, SaveThreads, gauge_bytes_read, open_limits, save_check_within, save_figures, save_growth,
    save_parts_owned,
};

/// A shape with `id`, a cell, and `text` for its words.
fn shape(id: u32, text: &str) -> Shape {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(&format!("{id}"))));
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(sheet);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() }));
    shape
}

/// A shape that shows a picture of `bytes`, which are the same allocation wherever the same `Media` is held.
fn picture(id: u32, media: &Arc<Media>) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::clone(media)), ..ForeignData::default() }));
    shape
}

fn media(bytes: Vec<u8>) -> Arc<Media> {
    Arc::new(Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) })
}

fn drawing(shapes: Vec<Shape>) -> Document {
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

/// The bytes of the largest part the save makes, of all of them, and of the blobs.
fn written(doc: &Document) -> (u64, u64) {
    let (mut largest, mut all) = (0u64, 0u64);
    save_parts_owned(doc, &mut MemBlobs::new(), &open_limits(), SaveThreads::ONE, &mut |part| {
        let n = u64::try_from(part.bytes.len()).unwrap();
        all += n;
        if !matches!(part.role, PartRole::Document) {
            largest = largest.max(n);
        }
        Ok(())
    })
    .unwrap();
    (largest, all)
}

fn refused(doc: &Document, caps: SaveCaps, what: &str) {
    match save_check_within(doc, &caps) {
        Err(CodecError::Limit { what: said, .. }) => assert_eq!(said, what),
        other => panic!("{what}: {other:?}"),
    }
}

#[test]
fn a_check_within_caps_smaller_than_the_drawing_refuses_it_and_one_within_the_caps_of_a_save_does_not() {
    let pictures = media(vec![7; 5_000]);
    let mut shapes: Vec<Shape> = (1..=40).map(|i| shape(i, &"w".repeat(500))).collect();
    shapes.push(picture(41, &pictures));
    let doc = drawing(shapes);
    let open = SaveCaps::open();
    assert!(save_check_within(&doc, &open).is_ok());
    let (largest, all) = written(&doc);
    // Each cap one under what the drawing is of it, the others the save's own.
    refused(&doc, SaveCaps { part_bytes: largest - 1, ..open }, "bytes in one part as written");
    refused(&doc, SaveCaps { package_bytes: all + 4_999, ..open }, "bytes in the package as written");
    refused(&doc, SaveCaps { blob_bytes: 4_999, ..open }, "bytes of pictures and parts in the drawing");
    refused(&doc, SaveCaps { parts: 2, ..open }, "parts in the package");
    refused(&doc, SaveCaps { items: 50, ..open }, "items in the drawing");
    // And as much as the drawing is passes.
    assert!(save_check_within(&doc, &SaveCaps { part_bytes: largest, blob_bytes: 5_000, parts: 3, ..open }).is_ok());
    // The items of one child, and of a part, are the shape's and the page's.
    refused(&doc, SaveCaps { child_items: 3, ..open }, "XML items in one element of a part");
    refused(&doc, SaveCaps { part_items: 100, ..open }, "XML items in one part");
    refused(&doc, SaveCaps { document_items: 1, ..open }, "XML items in one part");
}

#[test]
fn a_cap_larger_than_the_saves_own_changes_nothing() {
    let open = SaveCaps::open();
    let more = SaveCaps {
        part_bytes: u64::MAX,
        package_bytes: u64::MAX,
        blob_bytes: u64::MAX,
        items: u64::MAX,
        part_items: u64::MAX,
        child_items: u64::MAX,
        document_items: u64::MAX,
        parts: u64::MAX,
        ..open
    };
    let doc = drawing(vec![shape(1, "x")]);
    assert!(save_check_within(&doc, &more).is_ok());
}

// ------------------------------------------------------------------------------------------------------------------------------- the figures

/// The save of `doc` is within its figures: a check within caps that are the figures passes.
fn within_its_figures(doc: &Document, what: &str) {
    let f = save_figures(doc);
    let caps = SaveCaps {
        part_bytes: f.part_bytes,
        package_bytes: f.package_bytes + f.blob_bytes,
        blob_bytes: f.blob_bytes,
        items: f.items,
        part_items: f.part_items,
        child_items: f.child_items,
        document_items: f.document_items,
        parts: f.parts + f.blobs,
        ..SaveCaps::open()
    };
    assert_eq!(save_check_within(doc, &caps), Ok(()), "{what}: {f:?}");
}

/// A figure of an edited drawing, kept from the one before it and the growth of the edit, is never under the figure of a walk of it.
fn bounds(before: &Document, next: &Document, what: &str) {
    let bound = save_figures(before).after(&save_growth(before, next));
    let whole = save_figures(next);
    for (name, bound, whole) in [
        ("charge", bound.charge, whole.charge),
        ("part bytes", bound.part_bytes, whole.part_bytes),
        ("package bytes", bound.package_bytes, whole.package_bytes),
        ("items", bound.items, whole.items),
        ("part items", bound.part_items, whole.part_items),
        ("child items", bound.child_items, whole.child_items),
        ("document items", bound.document_items, whole.document_items),
        ("blob bytes", bound.blob_bytes, whole.blob_bytes),
        ("blobs", bound.blobs, whole.blobs),
    ] {
        assert!(bound >= whole, "{what}: {name} {bound} under {whole}");
    }
    assert_eq!(bound.parts, whole.parts, "{what}");
}

/// A shape with a sheet of sections and rows, a text with markers and escapes, and names.
fn rich(id: u32, words: &Arc<str>, shared: &Arc<Section>) -> Shape {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(&format!("{id}"))));
    sheet.cells.insert(CellName::new("Width"), Cell::with_formula("Height*0.5+1\"mm\"", None));
    let mut user = Section::new("User", None);
    for k in 0..5 {
        let mut row = Row { name: Some(Arc::from(format!("r{k}\"&<>"))), ..Row::default() };
        row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("a\n\"b\" & <c>")));
        user.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(user));
    sheet.sections.push(Arc::clone(shared));
    let mut shape = Shape::new(id);
    shape.name = Some(Arc::from("A \"name\""));
    shape.sheet = Arc::new(sheet);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Chars(Arc::clone(words)), TextPart::Pp(0)], ..Text::default() }));
    shape
}

fn geometry_section() -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(0));
    for k in 0..20u32 {
        let mut row = Row { ix: Some(k + 1), row_type: Some(Arc::from("RelLineTo")), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::constant(Value::from_text("0.5")));
        row.cells.insert(CellName::new("Y"), Cell::with_formula("Height*1", None));
        section.rows.push(Arc::new(row));
    }
    Arc::new(section)
}

fn rich_drawing(n: u32) -> Document {
    let words: Arc<str> = Arc::from("some \"words\" & more\n".repeat(20));
    let section = geometry_section();
    let pictures = media(vec![9; 3_000]);
    let mut shapes: Vec<Shape> = (1..=n).map(|i| rich(i, &words, &section)).collect();
    shapes.push(picture(n + 1, &pictures));
    let mut group = Shape::new(n + 2);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec((0..5).map(|i| Arc::new(rich(n + 10 + i, &words, &section))).collect());
    shapes.push(group);
    let mut doc = drawing(shapes);
    doc.styles.push(Arc::new(Style::default()));
    doc
}

/// `n` shapes that hold one list of kept nodes, a tree of elements of another namespace.
fn kept_drawing(n: u32) -> Document {
    let leaf = |i: usize| {
        RawNode::Element(RawElement {
            name: Arc::from("x:c"),
            attrs: RawAttrs::from_pairs([("a", "1"), ("b", format!("{i}\"&{}", "v".repeat(100)).as_str())]),
            children: Vec::new(),
        })
    };
    let mut children: Vec<RawNode> = (0..300).map(leaf).collect();
    children.push(RawNode::Text(Arc::from("a text")));
    children.push(RawNode::Comment(Arc::from("a comment")));
    children.push(RawNode::Pi { target: Arc::from("x"), data: Arc::from("data") });
    let tree = RawNode::Element(RawElement { name: Arc::from("x:k"), attrs: RawAttrs::from_pairs([("xmlns:x", "urn:kept")]), children });
    let mut shape = Shape::new(1);
    shape.passthrough = Passthrough::from_nodes(vec![Placed { after: 0, node: tree.clone() }]);
    // A text that keeps a node among its parts, and a foreign object that keeps one besides.
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("w")), TextPart::Raw(tree.clone())], ..Text::default() }));
    let foreign = ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Object"), ("ObjectType", "\"quoted\"")]),
        passthrough: Passthrough::from_nodes(vec![Placed { after: 0, node: tree }]),
        ..ForeignData::default()
    };
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(foreign));
    drawing((1..=n).map(|id| Shape { id, ..shape.clone() }).collect())
}

#[test]
fn what_many_places_share_is_read_once_by_a_walk_of_the_figures() {
    // A long string, a formula and a text that two hundred shapes hold, and a list of kept nodes: the walk is of what the drawing holds, and each place is counted without
    // reading it again.
    let words: Arc<str> = Arc::from("w".repeat(100_000));
    let mut shape = Shape::new(1);
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("User.words"), Cell::constant(Value::from_text(&words)));
    sheet.cells.insert(CellName::new("User.sum"), Cell::with_formula(&format!("SUM({})", vec!["1"; 400].join(",")), None));
    shape.sheet = Arc::new(sheet);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::clone(&words))], ..Text::default() }));
    // The two copies of the words, the formula and the names once for each shape, and the kept tree in the three places a shape holds it (about 33,000 bytes each): a walk that
    // reads it at each of the two hundred places reads millions.
    let held = 100_000 * 2 + 200 * 1_000 + 120_000;
    let mut doc = drawing((1..=200).map(|id| Shape { id, ..shape.clone() }).collect());
    let kept = kept_drawing(200);
    doc.pages.push(Arc::clone(kept.pages.get(0).unwrap()));
    let before = gauge_bytes_read();
    let figures = save_figures(&doc);
    let read = gauge_bytes_read() - before;
    assert!(read < held * 3, "{read} bytes read of {held} held");
    assert!(figures.part_bytes >= 200 * 100_000, "and each place the file says them is counted: {}", figures.part_bytes);
}

#[test]
fn the_figures_of_a_drawing_are_never_under_what_its_save_makes() {
    within_its_figures(&drawing(vec![]), "a page with nothing");
    within_its_figures(&drawing(vec![shape(1, "x")]), "one shape");
    within_its_figures(&rich_drawing(40), "a drawing of many kinds");
    within_its_figures(&kept_drawing(40), "a kept tree that many shapes hold");
    let mut copied = rich_drawing(10);
    let page = Arc::clone(copied.pages.get(0).unwrap());
    let mut second = Page::clone(&page);
    second.id = 2;
    second.name = Arc::from("Q");
    copied.pages.push(Arc::new(second));
    within_its_figures(&copied, "a page copied");
}

// ---------------------------------------------------------------------------------------------------- what one edit puts in more than one part

/// A list of connects, which a part says whole.
fn connects(n: u32) -> Connects {
    Connects::from_vec(
        (0..n)
            .map(|i| Connect {
                from_sheet: i,
                from_cell: Some(Arc::from("BeginX")),
                to_sheet: i + 1,
                to_cell: Some(Arc::from("PinX")),
                ..Connect::default()
            })
            .collect(),
    )
}

#[test]
fn the_largest_child_of_a_page_is_one_connect_and_not_the_list_of_them() {
    // Two thousand connects of two cells each, and nothing else: the save makes each of them a child of the root of the page.
    let mut page = Page::new(1, "P");
    page.connects = connects(2_000);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    let items = save_figures(&doc).child_items;
    let all = 2_000 * 9;
    assert!(items * 10 < all, "the largest child is {items} items of the {all} the connects have");
}

#[test]
fn the_largest_child_of_a_master_is_one_connect_and_not_the_list_of_them() {
    let master = Master { connects: connects(2_000), ..Master::default() };
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(master));
    let items = save_figures(&doc).child_items;
    let all = 2_000 * 9;
    assert!(items * 10 < all, "the largest child is {items} items of the {all} the connects have");
}

#[test]
fn pages_that_one_edit_copies_are_each_counted_whole() {
    // The copies hold the very shapes of the page they were made from: the walk of the drawing says them in each part, and so must the walk of the edit.
    let before = rich_drawing(40);
    let mut next = before.clone();
    for id in [2, 3, 4] {
        let mut copy = Page::clone(next.pages.get(0).unwrap());
        copy.id = id;
        copy.name = Arc::from(format!("P{id}"));
        next.pages.push(Arc::new(copy));
    }
    bounds(&before, &next, "three pages copied by one edit");
}

#[test]
fn what_two_new_pages_and_a_master_of_one_edit_hold_in_common_is_counted_in_each() {
    // One new sheet (with a section and a long text), one list of connects and one list of shapes, held by two new pages and a new master: each part says all three.
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("User.words"), Cell::constant(Value::from_text(&"w".repeat(4_000))));
    sheet.sections.push(geometry_section());
    let (sheet, connects) = (Arc::new(sheet), connects(60));
    let shapes = ShapeList::from_vec((1..=30).map(|id| Arc::new(shape(id, "text"))).collect());
    let before = drawing(vec![shape(1, "x")]);
    let mut next = before.clone();
    for id in [2, 3] {
        let mut page = Page::new(id, &format!("P{id}"));
        page.sheet = Arc::clone(&sheet);
        page.connects = connects.clone();
        page.shapes = shapes.clone();
        next.pages.push(Arc::new(page));
    }
    next.masters.push(Arc::new(Master {
        id: 1,
        name: Some(Arc::from("M")),
        sheet: Arc::clone(&sheet),
        connects: connects.clone(),
        shapes: shapes.clone(),
        ..Master::default()
    }));
    bounds(&before, &next, "what two pages and a master hold in common");
}

#[test]
fn shapes_that_an_edit_moves_to_another_page_are_counted_where_they_land() {
    // The shapes are the allocations the drawing before holds, in the other page: the page they leave is no smaller in the figures kept (nothing is taken away), and the page they
    // come to says them whole, so the figures that bound a part must say so.
    let mut before = rich_drawing(60);
    let mut second = Page::new(2, "Q");
    second.shapes = ShapeList::from_vec((1..=60).map(|id| Arc::new(shape(500 + id, &"q".repeat(300)))).collect());
    before.pages.push(Arc::new(second));
    let mut next = before.clone();
    let moved: Vec<Arc<Shape>> = {
        let first = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        (0..30).filter_map(|_| first.remove(0)).collect()
    };
    let second = &mut Arc::make_mut(next.pages.get_mut(1).unwrap()).shapes;
    for shape in moved {
        second.push(shape);
    }
    bounds(&before, &next, "thirty shapes moved to the other page");
    // The same, with the page they come to walked before the page they leave (a page that is the first of the list is walked first).
    let mut next = before.clone();
    let moved: Vec<Arc<Shape>> = {
        let second = &mut Arc::make_mut(next.pages.get_mut(1).unwrap()).shapes;
        (0..30).filter_map(|_| second.remove(0)).collect()
    };
    let first = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
    for shape in moved {
        first.push(shape);
    }
    bounds(&before, &next, "thirty shapes moved to the page before");
}

#[test]
fn what_the_cells_of_copies_hold_beside_their_values_is_counted_at_each_copy() {
    // Shapes of one edit, each with a sheet of its own, whose cells hold one text and one kept node beside their values.
    let extra = Arc::new(CellExtra {
        text: Some(Arc::from("w".repeat(4_000))),
        passthrough: Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Comment(Arc::from("c".repeat(2_000))) }]),
        ..CellExtra::default()
    });
    let shapes = (1..=30).map(|id| {
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("User.a"), Cell { extra: Some(Arc::clone(&extra)), ..Cell::constant(Value::from_text("1")) });
        Shape { id, sheet: Arc::new(sheet), ..Shape::new(id) }
    });
    bounds(&drawing(vec![]), &drawing(shapes.collect()), "cells that share what they hold beside their values");
}

#[test]
fn a_text_and_a_list_that_an_edit_changes_and_copies_are_counted_whole_at_each_copy() {
    // A long text and a long list of attributes: one edit adds to each in a shape and puts the shape's copies after it. What the shape had before is said again by every copy.
    let mut first = Shape::new(1);
    let parts = (0..70).map(|i| TextPart::Chars(Arc::from(format!("{i}{}", "w".repeat(200))))).collect();
    first.text = Some(Arc::new(Text { parts, ..Text::default() }));
    first.raw = RawAttrs::from_pairs((0..70).map(|i| (format!("a{i}"), "v".repeat(200))));
    let before = drawing(vec![first]);
    let mut next = before.clone();
    {
        let shapes = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        let changed = Arc::make_mut(shapes.get_mut(0).unwrap());
        Arc::make_mut(changed.text.as_mut().unwrap()).parts.push(TextPart::Chars(Arc::from("more")));
        changed.raw.push("more", "1");
        let changed = changed.clone();
        for id in 2..30 {
            shapes.push(Arc::new(Shape { id, ..changed.clone() }));
        }
    }
    bounds(&before, &next, "a changed text and list with their copies");
}

#[test]
fn the_figures_kept_through_an_edit_are_never_under_a_walk_of_the_drawing_it_made() {
    let before = rich_drawing(150);
    let words: Arc<str> = Arc::from("w".repeat(4_000));
    // A copy of a shape put before the shape it was made of, which shares its sheet and text.
    let mut next = before.clone();
    {
        let shapes = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        let copy = Arc::new(Shape { id: 900, ..Shape::clone(shapes.get(3).unwrap()) });
        shapes.insert(3, copy).unwrap();
    }
    bounds(&before, &next, "a copy before its original");
    // Copies that share their words in one edit.
    let mut next = before.clone();
    {
        let shapes = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        for id in 901..950 {
            let mut shape = Shape::new(id);
            shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::clone(&words))], ..Text::default() }));
            shapes.push(Arc::new(shape));
        }
    }
    bounds(&before, &next, "copies that share words");
    // Copies that share a kept tree in one edit.
    let held = kept_drawing(1);
    let mut next = held.clone();
    {
        let shapes = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        let first = Arc::clone(shapes.get(0).unwrap());
        for id in 2..30 {
            shapes.push(Arc::new(Shape { id, ..Shape::clone(&first) }));
        }
    }
    bounds(&held, &next, "copies that share a kept tree");
    // A page copied twice, each copy after the page.
    let mut next = before.clone();
    for id in [2, 3] {
        let mut copy = Page::clone(next.pages.get(0).unwrap());
        copy.id = id;
        copy.name = Arc::from(format!("P{id}"));
        let before_copy = next.clone();
        next.pages.insert(1, Arc::new(copy)).unwrap();
        bounds(&before_copy, &next, "a page copied");
    }
    // Shapes deleted, a cell written, a text replaced.
    let mut next = before.clone();
    {
        let shapes = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        shapes.remove(0).unwrap();
        let shape = Arc::make_mut(shapes.get_mut(7).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Height"), Cell::with_formula("1+2+3+4+5+6+7+8+9", None));
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::clone(&words))], ..Text::default() }));
    }
    bounds(&before, &next, "an edit of shapes");
    // A picture, a theme part and a copy of a picture shape.
    let mut next = before.clone();
    {
        let shapes = &mut Arc::make_mut(next.pages.get_mut(0).unwrap()).shapes;
        shapes.push(Arc::new(picture(960, &media(vec![1; 2_000]))));
    }
    bounds(&before, &next, "a picture");
}

// ------------------------------------------------------------------------------------------------------------------ what an object keeps beside its fields

/// A kept element of another namespace with `n` children, each of two attributes and a hundred bytes: about 150 bytes of XML each.
fn big_tree(n: usize) -> RawNode {
    let child = |i: usize| {
        RawNode::Element(RawElement {
            name: Arc::from("x:c"),
            attrs: RawAttrs::from_pairs([("a", "1"), ("b", format!("{i}{}", "v".repeat(100)).as_str())]),
            children: Vec::new(),
        })
    };
    RawNode::Element(RawElement {
        name: Arc::from("x:k"),
        attrs: RawAttrs::from_pairs([("xmlns:x", "urn:kept")]),
        children: (0..n).map(child).collect(),
    })
}

/// What an object keeps: one large element, and a few attributes.
fn big_kept() -> Kept {
    Kept { raw: RawAttrs::from_pairs([("x:a", "1"), ("x:b", "two")]), kept: Passthrough::from_nodes(vec![Placed { after: 0, node: big_tree(400) }]) }
}

/// A drawing of one shape that `edit` changes, among others that hold nothing.
fn shape_that(edit: impl FnOnce(&mut Shape)) -> Document {
    let mut kept = shape(1, "x");
    edit(&mut kept);
    drawing(vec![shape(2, "y"), kept, shape(3, "z")])
}

/// Attributes of `n` names, each with a value of a hundred bytes.
fn many_attrs(n: usize) -> RawAttrs {
    RawAttrs::from_pairs((0..n).map(|i| (format!("u{i}"), "v".repeat(100))))
}

/// A held value of `group` that holds what `big_kept` holds.
fn big_held(group: HeldGroup) -> Held {
    let Kept { raw, kept } = big_kept();
    Held { group, stamp: None, attrs: raw, kept }
}

/// A drawing of one shape, whose text `edit` changes.
fn text_that(edit: impl FnOnce(&mut Text)) -> Document {
    shape_that(|s| {
        if let Some(text) = s.text.as_mut() {
            edit(Arc::make_mut(text));
        }
    })
}

/// A drawing of one shape with a row in a section of its sheet, which `edit` changes.
fn row_that(edit: impl FnOnce(&mut Row)) -> Document {
    let mut row = Row { name: Some(Arc::from("r")), ..Row::default() };
    edit(&mut row);
    let mut user = Section::new("User", None);
    user.rows.push(Arc::new(row));
    shape_that(|s| {
        let mut sheet = Sheet::default();
        sheet.sections.push(Arc::new(user));
        s.sheet = Arc::new(sheet);
    })
}

/// A drawing of one page with a shape, which `edit` changes.
fn page_that(edit: impl FnOnce(&mut Page)) -> Document {
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape(1, "x"))]);
    edit(&mut page);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

/// A drawing of one shape with a cell of its sheet, whose extra `edit` changes.
fn cell_that(edit: impl FnOnce(&mut CellExtra)) -> Document {
    let mut extra = CellExtra::default();
    edit(&mut extra);
    shape_that(|s| {
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("User.a"), Cell { extra: Some(Arc::new(extra)), ..Cell::constant(Value::from_text("1")) });
        s.sheet = Arc::new(sheet);
    })
}

/// A drawing of one shape with a section of its sheet, which `edit` changes.
fn section_that(edit: impl FnOnce(&mut Section)) -> Document {
    let mut section = Section::new("User", None);
    edit(&mut section);
    shape_that(|s| {
        let mut sheet = Sheet::default();
        sheet.sections.push(Arc::new(section));
        s.sheet = Arc::new(sheet);
    })
}

/// A drawing of one shape whose sheet `edit` changes.
fn sheet_that(edit: impl FnOnce(&mut Sheet)) -> Document {
    let mut sheet = Sheet::default();
    edit(&mut sheet);
    shape_that(|s| s.sheet = Arc::new(sheet))
}

/// A drawing of one page with a connect, which `edit` changes.
fn connect_that(edit: impl FnOnce(&mut Connect)) -> Document {
    let mut connect = Connect::default();
    edit(&mut connect);
    page_that(|p| p.connects = Connects::from_vec(vec![connect]))
}

/// A drawing with a master, which `edit` changes.
fn master_that(edit: impl FnOnce(&mut Master)) -> Document {
    let mut master = Master::default();
    edit(&mut master);
    let mut doc = drawing(vec![shape(1, "x")]);
    doc.masters.push(Arc::new(master));
    doc
}

/// A drawing of one shape with a foreign object, which `edit` changes.
fn foreign_that(edit: impl FnOnce(&mut ForeignData)) -> Document {
    let mut foreign = ForeignData::default();
    edit(&mut foreign);
    shape_that(|s| {
        s.kind = ShapeType::Foreign;
        s.foreign = Some(Arc::new(foreign));
    })
}

#[test]
fn the_markup_a_shape_keeps_from_an_odg_is_within_the_figures_of_its_size() {
    within_its_figures(&shape_that(|s| s.ext.make_mut().odf.kept = big_kept()), "a shape's kept markup");
}

#[test]
fn the_units_a_shape_keeps_from_an_odg_are_within_the_figures_of_their_size() {
    within_its_figures(&shape_that(|s| s.ext.make_mut().odf.units = many_attrs(400)), "the units of a shape");
}

#[test]
fn the_held_values_of_a_shape_from_an_odg_are_within_the_figures_of_their_size() {
    within_its_figures(
        &shape_that(|s| s.ext.make_mut().odf.held = vec![big_held(HeldGroup::Fill), big_held(HeldGroup::Fill)]),
        "the held values of a shape",
    );
}

#[test]
fn the_style_name_a_shape_keeps_from_an_odg_is_within_the_figures_of_its_size() {
    within_its_figures(&shape_that(|s| s.ext.make_mut().odf.style_name = Some(Arc::from("s".repeat(5_000)))), "the style name of a shape");
}

#[test]
fn the_elements_a_shape_keeps_of_another_file_are_within_the_figures_of_their_size() {
    within_its_figures(&shape_that(|s| s.ext.make_mut().vsdx.0 = vec![(Arc::from("Rest"), big_kept())]), "the elements of a file it had no slot for");
}

#[test]
fn what_a_newer_build_wrote_in_a_shape_is_within_the_figures_of_its_size() {
    within_its_figures(&shape_that(|s| s.ext.make_mut().native = big_kept()), "what a newer build wrote in a shape");
}

#[test]
fn the_markup_a_row_keeps_from_an_odg_is_within_the_figures_of_its_size() {
    within_its_figures(&row_that(|r| r.ext.make_mut().odf.kept = big_kept()), "a row's kept markup");
}

#[test]
fn the_held_value_of_a_row_from_an_odg_is_within_the_figures_of_its_size() {
    within_its_figures(&row_that(|r| r.ext.make_mut().odf.held = Some(big_held(HeldGroup::Glue))), "a row's held value");
}

#[test]
fn what_a_newer_build_wrote_in_a_row_is_within_the_figures_of_its_size() {
    within_its_figures(&row_that(|r| r.ext.make_mut().native = big_kept()), "a row's newer content");
}

#[test]
fn the_markup_a_text_keeps_from_an_odg_is_within_the_figures_of_its_size() {
    within_its_figures(&text_that(|t| t.ext.make_mut().odf.kept = big_kept()), "a text's kept markup");
}

#[test]
fn the_paragraph_element_a_text_keeps_from_an_odg_is_within_the_figures_of_its_size() {
    let paragraph = OdfParagraph {
        element: Some(Arc::new(RawElement { name: Arc::from("x:p"), attrs: RawAttrs::new(), children: vec![big_tree(400)] })),
        ..OdfParagraph::default()
    };
    within_its_figures(&text_that(|t| t.ext.make_mut().odf.paragraphs = vec![paragraph]), "a text's paragraph");
}

#[test]
fn the_markup_a_page_keeps_from_an_odg_is_within_the_figures_of_its_size() {
    within_its_figures(&page_that(|p| p.ext.make_mut().odf.kept = big_kept()), "a page's kept markup");
}

#[test]
fn the_units_a_page_keeps_from_an_odg_are_within_the_figures_of_their_size() {
    within_its_figures(&page_that(|p| p.ext.make_mut().odf.units = many_attrs(400)), "a page's units");
}

#[test]
fn what_a_newer_build_wrote_in_a_page_is_within_the_figures_of_its_size() {
    within_its_figures(&page_that(|p| p.ext.make_mut().native = big_kept()), "a page's newer content");
}

#[test]
fn what_a_newer_build_wrote_in_a_cell_is_within_the_figures_of_its_size() {
    within_its_figures(&cell_that(|c| c.ext.make_mut().native = big_kept()), "a cell's newer content");
}

#[test]
fn what_a_newer_build_wrote_in_a_section_is_within_the_figures_of_its_size() {
    within_its_figures(&section_that(|s| s.ext.make_mut().native = big_kept()), "a section's newer content");
}

#[test]
fn what_a_newer_build_wrote_in_a_sheet_is_within_the_figures_of_its_size() {
    within_its_figures(&sheet_that(|s| s.ext.make_mut().native = big_kept()), "a sheet's newer content");
}

#[test]
fn what_a_newer_build_wrote_in_a_connect_is_within_the_figures_of_its_size() {
    within_its_figures(&connect_that(|c| c.ext.make_mut().native = big_kept()), "a connect's newer content");
}

#[test]
fn what_a_newer_build_wrote_in_a_master_is_within_the_figures_of_its_size() {
    within_its_figures(&master_that(|m| m.ext.make_mut().native = big_kept()), "a master's newer content");
}

#[test]
fn what_a_newer_build_wrote_in_a_foreign_object_is_within_the_figures_of_its_size() {
    within_its_figures(&foreign_that(|f| f.ext.make_mut().native = big_kept()), "a foreign object's newer content");
}

#[test]
fn a_large_unknown_child_of_the_root_is_within_the_figures_of_its_size() {
    let mut doc = drawing(vec![shape(1, "x")]);
    doc.ext.make_mut().native.kept = big_kept().kept;
    within_its_figures(&doc, "a large unknown child of the root");
}

#[test]
fn many_unknown_attributes_of_the_root_are_within_the_figures_of_their_size() {
    let mut doc = drawing(vec![shape(1, "x")]);
    doc.ext.make_mut().native.raw = RawAttrs::from_pairs((0..300).map(|i| (format!("x:a{i}"), "v".repeat(200))));
    within_its_figures(&doc, "unknown attributes of the root");
}

#[test]
fn an_edit_that_adds_what_an_object_keeps_is_counted_by_its_growth() {
    let before = shape_that(|_| {});
    bounds(&before, &shape_that(|s| s.ext.make_mut().odf.kept = big_kept()), "a shape that keeps markup");
    let mut next = before.clone();
    next.ext.make_mut().native.kept = big_kept().kept;
    bounds(&before, &next, "a document that keeps a child of its root");
}
