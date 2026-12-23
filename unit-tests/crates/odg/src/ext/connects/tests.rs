use diacraft_doc::{Cell, CellName, Shape, ShapeList, ShapeType, Value};

use super::*;

/// The row of the reader for the begin of the line 3 glued to the whole of the shape 1.
const BEGIN_TO_1: &str = "3 BeginX 9 > 1 PinX 3";

/// A shape with the cells `cells`, each a name with its formula (or none) and its value.
fn shape(id: u32, cells: &[(&str, Option<&str>, f64)]) -> Shape {
    let mut shape = Shape::new(id);
    for (name, formula, value) in cells {
        let cell = Cell::read(*formula, Some(&value.to_string()), None, None, &mut 64);
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
    }
    shape
}

/// The line `id` from (1, 2) to (3, 4).
fn line(id: u32) -> Shape {
    shape(id, &[("BeginX", None, 1.0), ("BeginY", None, 2.0), ("EndX", None, 3.0), ("EndY", None, 4.0)])
}

/// A page of the line 3, the shapes 1 and 2 and the guide 8, with the rows `rows`.
fn page(rows: Vec<Connect>) -> Page {
    let mut guide = shape(8, &[("PinX", None, 0.0), ("PinY", None, 2.0)]);
    guide.kind = ShapeType::Guide;
    let shapes = vec![shape(1, &[("PinX", None, 1.0), ("PinY", None, 5.0)]), shape(2, &[]), line(3), guide];
    page_of(shapes, rows)
}

fn page_of(shapes: Vec<Shape>, rows: Vec<Connect>) -> Page {
    let mut page = Page::new(7, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    page.connects = Connects::from_vec(rows);
    page
}

/// A row from (shape, cell, part) to (shape, cell, part), a cell of no letters being none.
fn row(from: (u32, &str, Option<u32>), to: (u32, &str, Option<u32>)) -> Connect {
    let cell = |name: &str| (!name.is_empty()).then(|| Arc::from(name));
    Connect {
        from_sheet: from.0,
        from_cell: cell(from.1),
        from_part: from.2,
        to_sheet: to.0,
        to_cell: cell(to.1),
        to_part: to.2,
        ..Connect::default()
    }
}

/// What a row says with its cells and parts, in words.
fn words(row: &Connect) -> String {
    let text = |cell: &Option<Arc<str>>| cell.as_deref().unwrap_or("-").to_owned();
    let number = |part: Option<u32>| part.map_or("-".to_owned(), |part| part.to_string());
    let (from, to) = ((text(&row.from_cell), number(row.from_part)), (text(&row.to_cell), number(row.to_part)));
    format!("{} {} {} > {} {} {}", row.from_sheet, from.0, from.1, row.to_sheet, to.0, to.1)
}

/// The rows the elements of `page` say and the rows DiaCraft's data keeps, in words; `None` when the page is as it was.
fn taken(page: &Page) -> Option<(Vec<String>, Vec<String>)> {
    let (said, kept) = take_page(page, &mut 0)?;
    Some((said.iter().map(words).collect(), kept.iter().map(|kept| words(&kept.row)).collect()))
}

#[test]
fn a_row_the_reader_makes_is_the_page_s_and_nothing_is_kept_of_it() {
    let whole = row((3, "BeginX", Some(9)), (1, "PinX", Some(3)));
    let point = row((3, "EndX", Some(12)), (2, "Connections.X3", Some(102)));
    assert_eq!(taken(&page(vec![whole, point])), None);
    assert_eq!(taken(&page(Vec::new())), None);
}

#[test]
fn a_row_with_no_parts_is_the_glue_its_cells_name_and_its_spelling_is_kept() {
    let spelled = [
        (row((3, "BeginX", None), (1, "PinX", None)), BEGIN_TO_1),
        (row((3, "BeginY", None), (1, "", None)), BEGIN_TO_1),
        (row((3, "", Some(7)), (1, "PinY", None)), BEGIN_TO_1),
        (row((3, "EndX", None), (2, "Connections.X3", None)), "3 EndX 12 > 2 Connections.X3 102"),
        (row((3, "EndY", None), (2, "Connections.Row_3.Y", None)), "3 EndX 12 > 2 Connections.X3 102"),
    ];
    for (given, said) in spelled {
        let kept = words(&given);
        assert_eq!(taken(&page(vec![given])), Some((vec![said.to_owned()], vec![kept])));
    }
}

#[test]
fn a_row_that_names_neither_part_nor_cell_is_glued_to_the_point_the_end_s_own_formula_names() {
    let mut glued = page(vec![row((3, "EndX", None), (2, "", None))]);
    let formula = "PAR(PNT(Sheet.2!Connections.X4,Sheet.2!Connections.Y4))";
    let end = Cell::read(Some(formula), Some("3"), None, None, &mut 64);
    Arc::make_mut(&mut Arc::make_mut(glued.shapes.get_mut(2).unwrap()).sheet).cells.insert(CellName::new("EndX"), end);
    assert_eq!(taken(&glued).unwrap().0, ["3 EndX 12 > 2 Connections.X4 103"]);
    // A formula of a point of another shape is no word of this one.
    glued.connects = Connects::from_vec(vec![row((3, "EndX", None), (1, "", None))]);
    assert_eq!(taken(&glued).unwrap().0, ["3 EndX 12 > 1 PinX 3"]);
}

#[test]
fn a_row_no_element_says_is_kept_whole_and_leaves_the_page() {
    let alone = [
        ("an end held by a guide", row((3, "BeginX", Some(7)), (8, "Angle", Some(4)))),
        ("a side of a shape held by a guide", row((1, "LocPinY", Some(5)), (8, "PinY", Some(2)))),
        ("a guide named by its pin", row((3, "BeginX", None), (8, "PinX", None))),
        ("a shape the page does not hold, glued", row((9, "BeginX", Some(9)), (1, "PinX", Some(3)))),
        ("a shape the page does not hold, glued to", row((3, "BeginX", Some(9)), (9, "PinX", Some(3)))),
        ("a cell of no point", row((3, "BeginX", Some(9)), (1, "Width", None))),
        ("a point past the ones a section holds", row((3, "BeginX", Some(9)), (1, "", Some(u32::MAX)))),
        ("no end", row((3, "Width", None), (1, "PinX", Some(3)))),
    ];
    for (what, given) in alone {
        let kept = words(&given);
        assert_eq!(taken(&page(vec![given])), Some((Vec::new(), vec![kept])), "{what}");
    }
}

#[test]
fn an_end_has_one_place_and_the_second_row_of_it_is_kept() {
    let (first, second) = (row((3, "BeginX", Some(9)), (1, "PinX", Some(3))), row((3, "BeginY", Some(9)), (2, "PinY", Some(3))));
    assert_eq!(taken(&page(vec![first, second.clone()])), Some((vec![BEGIN_TO_1.to_owned()], vec![words(&second)])));
}

#[test]
fn the_spellings_come_before_the_rows_of_their_own_whatever_the_order_of_the_page() {
    let guide = row((3, "EndX", Some(10)), (8, "Angle", Some(4)));
    let (whole, line_5) = (row((3, "BeginX", None), (1, "PinX", None)), row((5, "BeginX", None), (1, "PinX", None)));
    let shapes = |rows| {
        page_of(
            vec![shape(1, &[]), line(5), line(3), {
                let mut g = shape(8, &[]);
                g.kind = ShapeType::Guide;
                g
            }],
            rows,
        )
    };
    let one = taken(&shapes(vec![guide.clone(), line_5.clone(), whole.clone()])).unwrap().1;
    let other = taken(&shapes(vec![whole.clone(), guide.clone(), line_5.clone()])).unwrap().1;
    assert_eq!(one, [words(&whole), words(&line_5), words(&guide)]);
    assert_eq!(one, other);
}

#[test]
fn a_row_diacraft_worked_out_stays_where_an_element_says_it_and_is_worked_out_again_where_none_does() {
    let derived = |row: Connect| Connect { derived: true, ..row };
    let (said, unsaid) = (row((3, "BeginX", None), (1, "Connections.X1", None)), row((1, "PinX", None), (2, "Connections.X1", None)));
    assert_eq!(
        taken(&page(vec![derived(said), derived(unsaid)])),
        Some((vec!["3 BeginX 9 > 1 Connections.X1 100".to_owned()], Vec::new())),
        "neither is data to keep"
    );
}

#[test]
fn a_kept_row_is_read_as_it_was_written() {
    let rows = vec![
        row((3, "BeginX", None), (1, "PinX", None)),
        row((3, "EndX", Some(10)), (8, "Angle", Some(4))),
        row((1, "", Some(5)), (8, "", Some(2))),
        row((9, "BeginX", Some(9)), (6, "PinX", Some(3))),
        row((9, "BeginX", Some(9)), (1, "PinX", Some(3))),
        row((3, "Width", Some(9)), (9, "a \"b\" <c>", Some(3))),
    ];
    let count = rows.len();
    let kept = take_page(&page(rows), &mut 0).unwrap().1;
    assert_eq!(kept.len(), count);
    for row in &kept {
        let el = diacraft_container::xml::El { name: "diacraft:connect".to_owned(), attrs: row.attrs(), children: Vec::new() };
        assert_eq!(KeptRow::read(&el).as_ref(), Some(row));
    }
    assert_eq!(
        kept.iter().map(|kept| (kept.by_element, kept.missing, kept.at)).collect::<Vec<_>>(),
        [
            (true, [false, false], None),
            (false, [false, false], Some((3_000_000, 4_000_000))),
            (false, [false, false], Some((1_000_000, 5_000_000))),
            (false, [true, true], None),
            (false, [true, false], None),
            (false, [false, true], Some((2_000_000, 3_000_000))),
        ]
    );
}

#[test]
fn an_element_that_is_no_row_of_the_writer_s_is_not_read() {
    let good = vec![("from", "3"), ("to", "1")];
    let read = |attrs: Vec<(&str, &str)>| {
        let attrs = attrs.into_iter().map(|(name, value)| (name.to_owned(), value.to_owned())).collect();
        KeptRow::read(&diacraft_container::xml::El { name: "diacraft:connect".to_owned(), attrs, children: Vec::new() })
    };
    assert!(read(good.clone()).is_some());
    for (name, value) in [
        ("from", "-3"),
        ("to", "x"),
        ("to", ""),
        ("to-part", "1.5"),
        ("from-part", "4294967296"),
        ("by", "me"),
        ("missing", "all"),
        ("at", "1"),
        ("at", "1 2 3"),
        ("at", "1 x"),
    ] {
        let mut attrs = good.clone();
        attrs.retain(|(held, _)| *held != name);
        attrs.push((name, value));
        assert_eq!(read(attrs), None, "{name}=\"{value}\"");
    }
    assert_eq!(read(vec![("to", "1")]), None);
}

#[test]
fn a_kept_row_holds_while_the_shape_it_is_from_stands_where_it_stood_and_the_same_shapes_are_there() {
    let guided = row((3, "BeginX", Some(7)), (8, "Angle", Some(4)));
    let before = page(vec![guided.clone()]);
    let kept = take_page(&before, &mut 0).unwrap().1;
    let holds = |page: &Page| kept[0].holds_on(&OnPage::of(page, &mut 0));
    assert!(holds(&before));
    let moved = |by: f64| {
        let mut now = before.clone();
        let sheet = &mut Arc::make_mut(now.shapes.get_mut(2).unwrap()).sheet;
        Arc::make_mut(sheet).cells.insert(CellName::new("BeginX"), Cell::constant(Value::from_text(&(1.0 + by).to_string())));
        now
    };
    assert!(holds(&moved(0.0005)), "the rounding of a file's length");
    assert!(!holds(&moved(0.01)), "another program moved the end");
    let without_guide = page_of(vec![line(3)], Vec::new());
    assert!(!holds(&without_guide), "another program took the guide away");
    let missing = take_page(&page(vec![row((3, "BeginX", Some(9)), (9, "PinX", Some(3)))]), &mut 0).unwrap().1;
    assert!(missing[0].holds_on(&OnPage::of(&before, &mut 0)) && !missing[0].ties());
    let with_nine = page_of(vec![shape(9, &[]), line(3)], Vec::new());
    assert!(!missing[0].holds_on(&OnPage::of(&with_nine, &mut 0)), "a row that named no shape names none that came later");
}

#[test]
fn a_member_s_end_is_placed_on_the_page_and_a_deleted_member_is_no_shape() {
    let mut group = shape(4, &[("PinX", None, 11.0), ("PinY", None, 22.0), ("LocPinX", None, 1.0), ("LocPinY", None, 2.0)]);
    let mut deleted = line(6);
    deleted.del = true;
    group.children = ShapeList::from_vec(vec![Arc::new(line(3)), Arc::new(deleted)]);
    let mut guide = shape(8, &[]);
    guide.kind = ShapeType::Guide;
    let page = page_of(vec![group, guide], Vec::new());
    let on_page = OnPage::of(&page, &mut 0);
    assert_eq!(on_page.place(&row((3, "BeginX", None), (8, "", None))), Some((11_000_000, 22_000_000)));
    assert_eq!(on_page.role(6), None);
    assert_eq!([3, 4, 8].map(|id| on_page.role(id)), [Some(Role::Line), Some(Role::Other), Some(Role::Guide)]);
}

#[test]
fn a_line_that_holds_shapes_says_its_glue_in_its_entry_and_keeps_the_parts_as_they_are() {
    let mut group = line(3);
    group.children = ShapeList::from_vec(vec![Arc::new(shape(30, &[]))]);
    let shapes = |rows| page_of(vec![shape(1, &[]), group.clone()], rows);
    assert_eq!(taken(&shapes(vec![row((3, "BeginX", None), (1, "PinX", None))])), None, "the entry has no other form of it");
    let bare = row((3, "BeginX", None), (1, "", None));
    assert_eq!(taken(&shapes(vec![bare.clone()])), Some((Vec::new(), vec![words(&bare)])), "the entry has no word for no cell");
}

#[test]
fn an_end_is_glued_in_the_file_when_an_element_names_what_it_is_glued_to() {
    let rows = vec![row((3, "BeginX", Some(9)), (1, "PinX", Some(3))), row((3, "EndX", Some(10)), (8, "Angle", Some(4)))];
    let whole = EndGlue::of(&rows[0]);
    assert_eq!(glued_ends(&page(rows)).0, HashMap::from([(3, [Some(whole), None])]));
    let by_cell = page(vec![row((3, "EndX", None), (2, "Connections.X2", None)), row((3, "EndX", Some(12)), (1, "PinX", Some(3)))]);
    let point = EndGlue::of(&row((3, "EndX", Some(12)), (2, "Connections.X2", Some(101))));
    assert_eq!(glued_ends(&by_cell).0, HashMap::from([(3, [None, Some(point)])]), "the first row of an end is the one an element says");
    let guided = page(vec![row((3, "EndX", Some(10)), (8, "Angle", Some(4)))]);
    assert_eq!(glued_ends(&guided).0, HashMap::new());
    let bare = page(vec![row((3, "EndX", None), (2, "", None))]);
    assert_eq!(glued_ends(&bare).0, HashMap::from([(3, [None, None])]), "the end's own formula says the point");
    assert_eq!(glued_ends(&page(Vec::new())), (HashMap::new(), 0));
}
