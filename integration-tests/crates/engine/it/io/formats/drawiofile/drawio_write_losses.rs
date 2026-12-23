//! What Copy as draw.io Diagram and Save As draw.io leave out, and what they cost, on drawings built to be awkward (M-OUT): a loss is counted or the write is
//! refused in words, a link and a glue point go where the cell is written, and a cost is held to a count of the model's work (`diacraft_doc::work`), never to a time.

use diacraft_doc::{CellAddr, Connect, Connects, Document, Owner, Resolver, RowKey, SectionKey, SheetRef, TextPart, work};
use diacraft_engine::draw::{DrawingBudgets, copy_diagram, save_drawio_within, save_drawio_within_budgets};
use diacraft_engine::drawiofile::written::words;
use diacraft_mxfile::write_file::FileLimits;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, ShapeBuilder};
use std::sync::Arc;

use crate::io::formats::drawiofile::drawio_save_shapes::{
    attr, boxed, cell, flag, geometry_at, key_of, letter, lines, one_page, options, rect, reopen, save, stencil_of, style_of, v25_doc,
};

/// How many of the write's notes of `class` there are.
fn count(doc: &Document, class: &str) -> u64 {
    save(doc).1.written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

/// A `Hyperlink` row `name` of `shape` that goes to `address`.
fn link(shape: ShapeBuilder, name: &str, address: &str) -> ShapeBuilder {
    shape.row_cell("Hyperlink", None, RowKey::name(name), "Address", address)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ links and data

#[test]
fn a_copy_says_which_links_it_did_not_write() {
    // The second web link of one shape, and the one link of another that has no place.
    let two = link(link(rect(1, 2.0, 2.0, 1.0, 1.0), "Row_1", "https://a.example/"), "Row_2", "https://b.example/");
    let file = link(rect(2, 4.0, 2.0, 1.0, 1.0), "Row_1", "file:///tmp/x");
    let doc = one_page(letter().shape(two).shape(file));
    let copy = copy_diagram(&doc, 1, &[1, 2]).expect("a copy");
    assert_eq!(copy.notes, ["2 links were not written: a copy keeps only a shape's first link, when it is a web or email address"]);
    let one = copy_diagram(&doc, 1, &[2]).expect("a copy");
    assert_eq!(one.notes, ["1 link was not written: a copy keeps only a shape's first link, when it is a web or email address"]);
}

/// A shape whose own rows and its master's come to more than the model's rows of a section: they are never left out with no word.
#[test]
fn a_shape_with_more_shape_data_than_is_read_is_refused_in_words() {
    let rows = |mut shape: ShapeBuilder, prefix: &str, n: u32| {
        for i in 0..n {
            shape = shape.row_cell("Property", None, RowKey::name(&format!("{prefix}{i}")), "Value", "1");
        }
        shape
    };
    let half = u32::try_from(diacraft_doc::MAX_ROWS_PER_SECTION).unwrap() / 2;
    let master = MasterBuilder::new().shape(rows(ShapeBuilder::new(5).cell("Width", "1").cell("Height", "1"), "M", half));
    let instance = rows(rect(1, 2.0, 2.0, 1.0, 1.0).master(1), "I", half + 1);
    let doc = DocBuilder::new().master(1, master).page(1, letter().shape(instance)).build();
    let said = save_drawio_within(&doc, &options(), &FileLimits::default()).expect_err("a save that cannot hold the data is refused");
    assert!(said.message.contains("shape data") && said.message.contains("Sheet.1"), "{}", said.message);
    let said = copy_diagram(&doc, 1, &[1]).expect_err("a copy that cannot hold the data is refused");
    assert!(said.message.contains("shape data"), "{}", said.message);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ text

/// The `Tabs` section is merged once for a label, whatever the number of paragraph rows the text names.
#[test]
fn a_labels_tab_stops_are_read_once_however_many_paragraphs_it_has() {
    const ROWS: u32 = 300;
    const PARAGRAPHS: u32 = 40;
    let mut shape = rect(1, 2.0, 2.0, 1.0, 1.0);
    for i in 0..ROWS {
        shape = shape.row_cell("Tabs", None, RowKey::Ix(i), "Position0", "0.5");
    }
    let parts = (0..PARAGRAPHS).flat_map(|i| [TextPart::Pp(i), TextPart::Tp(i), TextPart::Chars(Arc::from("word\n"))]).collect();
    let doc = one_page(letter().shape(shape.text_parts(parts)));
    work::reset();
    let copy = copy_diagram(&doc, 1, &[1]).expect("a copy");
    let merged = work::rows_merged();
    assert!(merged < u64::from(ROWS) * 4, "{merged} rows merged for {PARAGRAPHS} paragraphs and {ROWS} tab rows");
    // The stops are still seen: the paragraphs' formats are lost and counted.
    assert!(copy.xml.contains("word"), "{}", copy.xml);
    assert_eq!(count(&doc, "drawio_write_text_format_dropped"), 1);
}

/// Three empty lines are three empty paragraphs in the value, which an editor that shows HTML keeps. DiaCraft's own reader reads a label with no character as no text.
#[test]
fn a_label_of_line_breaks_alone_is_written() {
    let doc = one_page(letter().shape(rect(1, 2.0, 2.0, 1.0, 1.0).text("\n\n")));
    let copy = copy_diagram(&doc, 1, &[1]).expect("a copy");
    let value = attr(cell(&copy.xml, "2"), "value").unwrap_or_default();
    assert_eq!(value, "<div><br></div><div><br></div><div><br></div>", "{}", copy.xml);
    assert!(style_of(&copy.xml, "2").starts_with("html=1;"), "{}", style_of(&copy.xml, "2"));
    assert!(copy.notes.is_empty(), "{:?}", copy.notes);
    // A shape with no text still has no value.
    let plain = one_page(letter().shape(rect(1, 2.0, 2.0, 1.0, 1.0)));
    let copy = copy_diagram(&plain, 1, &[1]).expect("a copy");
    assert!(attr(cell(&copy.xml, "2"), "value").unwrap_or_default().is_empty(), "{}", copy.xml);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ outlines

/// A section of more rows than are read, after the sections of `shape`.
fn too_long(mut shape: ShapeBuilder, section: u32) -> ShapeBuilder {
    for i in 0..=100_000u32 {
        let row = RowKey::Ix(i + 1);
        shape = shape.row_type("Geometry", Some(section), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" });
        shape = shape.row_cell("Geometry", Some(section), row, "X", "0");
    }
    shape
}

/// A shape whose outline was not all read is counted, whether what is left is a rectangle or nothing.
#[test]
fn an_outline_cut_by_the_row_cap_is_a_box_that_is_counted() {
    // The first section is a whole box, which alone would be written `rounded=0` with no word.
    let doc = one_page(letter().shape(too_long(rect(1, 2.0, 2.0, 1.0, 1.0), 1)));
    assert_eq!(count(&doc, "drawio_write_outline_as_box"), 1);
    let (xml, _) = save(&doc);
    assert!(style_of(&xml, "s1").contains("rounded=0"), "{}", style_of(&xml, "s1"));
    assert!(!style_of(&xml, "s1").contains("fillColor=none"), "{}", style_of(&xml, "s1"));
    // A group whose one section is too long is not a plain group.
    let child = rect(2, 0.5, 0.5, 0.5, 0.5);
    let group = too_long(boxed(1, 2.0, 2.0, 1.0, 1.0), 0).group().child(child);
    let doc = one_page(letter().shape(group));
    assert_eq!(count(&doc, "drawio_write_outline_as_box"), 1);
    let (xml, _) = save(&doc);
    assert!(!style_of(&xml, "s1").starts_with("group"), "{}", style_of(&xml, "s1"));
}

/// The rows of all of a shape's `Geometry` sections together are held to one budget, before they are read.
#[test]
fn a_shapes_geometry_rows_are_read_within_one_budget() {
    const SECTIONS: u32 = 6;
    const EACH: u32 = 30_000;
    let mut shape = boxed(1, 2.0, 2.0, 1.0, 1.0);
    for section in 0..SECTIONS {
        for i in 0..EACH {
            let row = RowKey::Ix(i + 1);
            shape = shape.row_type("Geometry", Some(section), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" });
            shape = shape.row_cell("Geometry", Some(section), row, "X", "0");
        }
    }
    let doc = one_page(letter().shape(shape));
    work::reset();
    let copy = copy_diagram(&doc, 1, &[1]).expect("a copy");
    let merged = work::rows_merged();
    assert!(merged <= 110_000, "{merged} rows merged of {}", SECTIONS * EACH);
    assert_eq!(copy.notes, ["1 shape whose outline could not be written was written as a rectangle"]);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ one-dimensional shapes

/// A one-dimensional shape from (1, y) to (5, y), 4 in long, with no `Geometry`.
fn one_d(id: u32, y: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell("BeginX", "1")
        .cell("BeginY", &y.to_string())
        .cell("EndX", "5")
        .cell("EndY", &y.to_string())
        .cell("Width", "4")
        .cell("Height", "0")
        .cell("PinX", "3")
        .cell("PinY", &y.to_string())
        .cell("LocPinX", "2")
        .cell("LocPinY", "0")
        .cell("ObjType", "2")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01")
}

/// A curve is written as the box of its path, so fixed glue to a connection point is a share of that box, as its `points` are.
#[test]
fn glue_to_a_curve_written_as_its_box_is_a_share_of_that_box() {
    // The path spans x = 1 to 3 of the 4 in frame; the connection point stands at x = 1. A frame of no height, as a plain line's is, glues too.
    for height in [1.0, 0.0] {
        let middle = height / 2.0;
        let curve = one_d(1, 5.0).cell("Height", &height.to_string()).cell("LocPinY", &middle.to_string());
        let curve = geometry_at(curve, 0, &[("MoveTo", &[("X", 1.0), ("Y", middle)]), ("ArcTo", &[("X", 3.0), ("Y", middle), ("A", 0.5)])]);
        let curve = flag(curve, 0, "NoFill").row_cell("Connection", None, RowKey::Ix(0), "X", "1");
        let curve = curve.row_cell("Connection", None, RowKey::Ix(0), "Y", &middle.to_string());
        let line = flag(lines(one_d(2, 3.0), 0, &[(0.0, 0.0), (4.0, 0.0)]), 0, "NoFill");
        let mut doc = one_page(letter().shape(curve).shape(line));
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.connects = Connects::from_vec(vec![Connect {
            from_sheet: 2,
            from_cell: Some("EndX".into()),
            from_part: Some(12),
            to_sheet: 1,
            to_cell: Some("Connections.X1".into()),
            to_part: Some(100),
            ..Connect::default()
        }]);
        let (xml, _) = save(&doc);
        assert!(attr(cell(&xml, "s1"), "vertex").is_some(), "{}", cell(&xml, "s1"));
        let points = key_of(&xml, "s1", "points").expect("points");
        let glued = (key_of(&xml, "s2", "entryX"), key_of(&xml, "s2", "entryY"));
        let entry = format!("[[{},{}]]", glued.0.unwrap_or_default(), glued.1.unwrap_or_default());
        assert_eq!(entry, points, "height {height}: {}", style_of(&xml, "s2"));
    }
}

/// A turned ellipse of a one-dimensional shape is a path of curves, not an axis-aligned box of two of its corners.
#[test]
fn a_turned_ellipse_of_a_one_d_shape_keeps_its_size() {
    let ellipse = |angle: f64| {
        let shape =
            one_d(1, 5.0).cell("Width", "2").cell("Height", "1").cell("LocPinX", "1").cell("LocPinY", "0.5").cell("Angle", &angle.to_string());
        let shape = geometry_at(shape, 0, &[("Ellipse", &[("X", 1.0), ("Y", 0.5), ("A", 2.0), ("B", 0.5), ("C", 1.0), ("D", 1.0)])]);
        let (xml, _) = save(&one_page(letter().shape(shape)));
        stencil_of(&xml, "s1")
    };
    let turned = ellipse(std::f64::consts::FRAC_PI_4);
    assert!(!turned.contains("<ellipse") && turned.contains("<curve "), "{turned}");
    // A quarter turn keeps the ellipse's box, and it is an ellipse still.
    let quarter = ellipse(std::f64::consts::FRAC_PI_2);
    assert!(quarter.contains("<ellipse"), "{quarter}");
}

/// A route with line jumps is read from the section that is shown, not from the first one.
#[test]
fn a_route_with_line_jumps_is_read_from_the_section_that_is_shown() {
    let connector = ShapeBuilder::new(1)
        .cell("BeginX", "1")
        .cell("BeginY", "10.75")
        .cell("EndX", "3")
        .cell("EndY", "8.75")
        .cell("Width", "2")
        .cell("Height", "-2")
        .cell("PinX", "2")
        .cell("PinY", "9.75")
        .cell("LocPinX", "1")
        .cell("LocPinY", "-1")
        .cell("ObjType", "2")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .row_cell("User", None, RowKey::name("DiaCraftRoute"), "Value", "1");
    // The hidden section turns at the bottom left; the shown one at the top right, with a line jump on its way down.
    let connector = flag(flag(lines(connector, 0, &[(0.0, 0.0), (0.0, -2.0), (2.0, -2.0)]), 0, "NoFill"), 0, "NoShow");
    let connector = geometry_at(
        connector,
        1,
        &[
            ("MoveTo", &[("X", 0.0), ("Y", 0.0)]),
            ("LineTo", &[("X", 1.0), ("Y", 0.0)]),
            ("LineTo", &[("X", 1.0), ("Y", -0.9)]),
            ("ArcTo", &[("X", 1.0), ("Y", -1.1), ("A", 0.1)]),
            ("LineTo", &[("X", 1.0), ("Y", -2.0)]),
            ("LineTo", &[("X", 2.0), ("Y", -2.0)]),
        ],
    );
    let (xml, _) = save(&one_page(letter().shape(flag(connector, 1, "NoFill"))));
    let element = cell(&xml, "s1");
    assert!(
        element.contains(r#"<Array as="points"><mxPoint x="200" y="25"/><mxPoint x="200" y="225"/></Array>"#),
        "the shown route, its jump one leg: {element}"
    );
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ pages

/// The import's colour page made see-through by a hand is a page of its own: its colour is not a page's.
#[test]
fn a_see_through_colour_page_is_written_as_a_page() {
    let mut doc = v25_doc("0");
    let at = doc.find_shape(Owner::Page(4), 1).expect("the colour rectangle");
    let sheet = SheetRef::Shape(at);
    let found = Resolver::new(&doc).resolve(&sheet, &CellAddr::direct("FillForegndTrans")).and_then(|f| f.value.cell.map(|_| ()));
    assert!(found.is_none(), "the fixture holds no transparency");
    let page = Arc::make_mut(doc.pages.get_mut(4).unwrap());
    let mut shape = (**page.shapes.get(0).unwrap()).clone();
    Arc::make_mut(&mut shape.sheet)
        .set_cell(&CellAddr::direct("FillForegndTrans"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0.5")))
        .unwrap();
    page.shapes.set(0, Arc::new(shape)).unwrap();
    let (xml, saved) = save(&doc);
    assert_eq!(saved.pages, 5, "{xml}");
    assert!(!xml.contains("background=\""), "{xml}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawing's geometry budget

/// Instances of one master each read its rows: the rows of the whole drawing are held to one budget, and a shape past it is a box that is counted.
#[test]
#[expect(clippy::cast_precision_loss, reason = "ROWS is 100, so the point index and count are exact in f64")]
fn the_geometry_rows_of_a_drawing_are_read_within_one_budget() {
    const ROWS: usize = 100;
    const INSTANCES: u32 = 30;
    const BUDGET: usize = 1_000;
    // A zigzag, so that its outline is a stencil and no named one.
    let points: Vec<(f64, f64)> = (0..ROWS).map(|i| (i as f64 / ROWS as f64, if i % 2 == 0 { 0.0 } else { 0.5 })).collect();
    let master = MasterBuilder::new().shape(lines(ShapeBuilder::new(5).cell("Width", "1").cell("Height", "1"), 0, &points));
    let mut page = letter();
    for id in 1..=INSTANCES {
        page = page.shape(boxed(id, 2.0, 2.0, 1.0, 1.0).master(1));
    }
    let doc = DocBuilder::new().master(1, master).page(1, page).build();
    let (_, whole) = save(&doc);
    assert!(
        whole.written.notes.iter().all(|n| n.class != "drawio_write_outline_as_box"),
        "the fixture is read whole without a budget: {:?}",
        whole.written.notes
    );
    work::reset();
    let saved =
        save_drawio_within_budgets(&doc, &options(), &FileLimits::default(), DrawingBudgets { geometry: BUDGET, ..DrawingBudgets::default() })
            .expect("saved");
    let merged = work::rows_merged();
    assert!(merged <= BUDGET as u64 + 100, "{merged} rows merged for a budget of {BUDGET}");
    let boxes = saved.written.notes.iter().find(|n| n.class == "drawio_write_outline_as_box").map_or(0, |n| n.count);
    assert_eq!(boxes, u64::from(INSTANCES) - (BUDGET / ROWS) as u64, "{:?}", saved.written.notes);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawing's connection point and shape data budgets

/// How many of the write's notes of `class` there are, without a second save.
fn notes_of(written: &diacraft_engine::drawiofile::written::Written, class: &str) -> u64 {
    written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

/// The entries of a `points` value.
fn entries(points: &str) -> usize {
    points.matches("],[").count() + 1
}

/// A `Connection` row at each of `n` places across a shape's box.
fn connection_rows(mut shape: ShapeBuilder, n: u32) -> ShapeBuilder {
    for i in 0..n {
        let share = (f64::from(i) + 0.5) / f64::from(n);
        shape = shape.row_cell("Connection", None, RowKey::Ix(i), "X", &share.to_string()).row_cell("Connection", None, RowKey::Ix(i), "Y", "0.5");
    }
    shape
}

/// A `Prop` row for each of `n` fields.
fn property_rows(mut shape: ShapeBuilder, n: u32) -> ShapeBuilder {
    for i in 0..n {
        shape = shape.row_cell("Property", None, RowKey::name(&format!("Prop{i}")), "Value", "1");
    }
    shape
}

/// `n` instances of master 1 on one page, each a box, and a connector after them when one is named.
fn instances_of(master: MasterBuilder, n: u32, connector: Option<u32>) -> Document {
    let mut page = letter();
    for id in 1..=n {
        page = page.shape(boxed(id, 2.0 + f64::from(id) * 0.1, 2.0, 1.0, 1.0).master(1));
    }
    if let Some(id) = connector {
        page = page.shape(one_d(id, 8.0));
    }
    let mut doc = DocBuilder::new().master(1, master).page(1, page).build();
    if let Some(id) = connector {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
        page.connects = Connects::from_vec(vec![Connect {
            from_sheet: id,
            from_cell: Some("EndX".into()),
            from_part: Some(12),
            to_sheet: n,
            to_cell: Some("Connections.X50".into()),
            to_part: Some(150),
            ..Connect::default()
        }]);
    }
    doc
}

/// Instances of one master each read its `Connection` rows: the rows of the whole drawing are held to one budget, and a shape past it, or past its own 4,096, is written with no
/// `points` key and counted.
#[test]
fn the_connection_rows_of_a_drawing_are_read_within_one_budget() {
    const ROWS: u32 = 100;
    const INSTANCES: u32 = 30;
    const BUDGET: usize = 1_000;
    let master = || MasterBuilder::new().shape(connection_rows(ShapeBuilder::new(5).cell("Width", "1").cell("Height", "1"), ROWS));
    // With the default budget, every instance keeps its points.
    let doc = instances_of(master(), INSTANCES, None);
    let (xml, saved) = save(&doc);
    assert_eq!(notes_of(&saved.written, "drawio_write_points_dropped"), 0, "{:?}", saved.written.notes);
    for id in 1..=INSTANCES {
        let points = key_of(&xml, &format!("s{id}"), "points").expect("a shape within the budget keeps its points");
        assert_eq!(entries(&points), ROWS as usize, "s{id}: {points}");
    }
    // A budget of 1,000 rows holds ten instances of 100 rows; the other twenty are written without the key and counted.
    let budgets = DrawingBudgets { points: BUDGET, ..DrawingBudgets::default() };
    let saved = save_drawio_within_budgets(&doc, &options(), &FileLimits::default(), budgets).expect("the drawing is saved");
    let xml = std::str::from_utf8(&saved.bytes).expect("a file in UTF-8");
    for id in 1..=10 {
        let points = key_of(xml, &format!("s{id}"), "points").expect("within the budget");
        assert_eq!(entries(&points), ROWS as usize, "s{id}: {points}");
    }
    for id in 11..=INSTANCES {
        assert_eq!(key_of(xml, &format!("s{id}"), "points"), None, "s{id} is past the budget");
    }
    assert_eq!(notes_of(&saved.written, "drawio_write_points_dropped"), 20, "{:?}", saved.written.notes);
    // One shape past its own 4,096 rows has no key at all, where the writer once wrote `points=[]`, and is counted once.
    let doc = one_page(letter().shape(connection_rows(rect(1, 2.0, 2.0, 1.0, 1.0), 4_097)));
    let (xml, saved) = save(&doc);
    assert_eq!(key_of(&xml, "s1", "points"), None, "{}", style_of(&xml, "s1"));
    assert_eq!(notes_of(&saved.written, "drawio_write_points_dropped"), 1, "{:?}", saved.written.notes);
    let copy = copy_diagram(&doc, 1, &[1]).expect("a copy");
    assert!(!style_of(&copy.xml, "2").contains("points="), "{}", style_of(&copy.xml, "2"));
    assert_eq!(copy.notes, ["1 shape was written without its connection points, because it had more than could be written"]);
    // A connector glued to row 50 of the 30th instance still says where its end is, though that shape has no `points` key.
    let doc = instances_of(master(), INSTANCES, Some(INSTANCES + 1));
    let saved = save_drawio_within_budgets(&doc, &options(), &FileLimits::default(), budgets).expect("the drawing is saved");
    let xml = std::str::from_utf8(&saved.bytes).expect("a file in UTF-8");
    assert_eq!(key_of(xml, "s30", "points"), None, "{}", style_of(xml, "s30"));
    assert_eq!(key_of(xml, "s31", "entryX").as_deref(), Some("0.505"), "{}", style_of(xml, "s31"));
    assert_eq!(key_of(xml, "s31", "entryY").as_deref(), Some("0.5"), "{}", style_of(xml, "s31"));
    // Reopened, the 30th instance has the four standard rows and one more for the glued end.
    let back = reopen(xml);
    let page = back.first_foreground_page().expect("a page");
    let at = back.find_shape(Owner::Page(page.id), INSTANCES).expect("the 30th instance");
    let rows = Resolver::new(&back).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)).unwrap_or_default();
    assert_eq!(rows.len(), 5, "four standard rows and the glued end's");
}

/// Instances of one master each read its `Prop` rows: the rows of the whole write are held to one budget, and a write whose next shape or page would pass it is refused in
/// words with nothing written.
#[test]
fn the_shape_data_rows_of_a_drawing_are_read_within_one_budget() {
    const ROWS: u32 = 100;
    const INSTANCES: u32 = 30;
    let master = || MasterBuilder::new().shape(property_rows(ShapeBuilder::new(5).cell("Width", "1").cell("Height", "1"), ROWS));
    let doc = instances_of(master(), INSTANCES, None);
    // One row short: the write is refused in the drawing's words, and the 30th instance's rows are counted before any is read.
    let budgets = DrawingBudgets { data: 2_999, ..DrawingBudgets::default() };
    work::reset();
    let said =
        save_drawio_within_budgets(&doc, &options(), &FileLimits::default(), budgets).expect_err("a save past the drawing's budget is refused");
    assert_eq!(said.message, "the shapes and pages of the drawing have more than 4000000 rows of shape data in all, more than can be written");
    assert!(!said.bad_params, "{}", said.message);
    // The rows of a shape are read twice over (the properties, then the shape data window's fields): 29 instances are 5,800 rows merged, not all 30 instances' 6,000.
    let merged = work::rows_merged();
    assert!(merged < u64::from(INSTANCES) * u64::from(ROWS) * 2, "{merged} rows merged for a budget of 2,999");
    // The budget met exactly: every instance is written with its 100 properties.
    let budgets = DrawingBudgets { data: 3_000, ..DrawingBudgets::default() };
    let saved = save_drawio_within_budgets(&doc, &options(), &FileLimits::default(), budgets).expect("a drawing within the budget is saved");
    let xml = std::str::from_utf8(&saved.bytes).expect("a file in UTF-8");
    assert_eq!(xml.matches("<UserObject").count(), INSTANCES as usize, "{xml}");
    assert_eq!(xml.matches("Prop0=\"1\"").count(), INSTANCES as usize, "a wrapper of 100 properties for each instance");
    assert_eq!(xml.matches("Prop99=\"1\"").count(), INSTANCES as usize, "a wrapper of 100 properties for each instance");
    // A copy takes the same budget rule: with the default budget, all 30 shapes are written.
    let ids: Vec<u32> = (1..=INSTANCES).collect();
    let copy = copy_diagram(&doc, 1, &ids).expect("a copy within the budget");
    assert_eq!(copy.xml.matches("<UserObject").count(), INSTANCES as usize);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a cut route

/// A connector whose route was not all read is written with what was read, or straight, and said.
#[test]
fn a_connector_whose_route_was_cut_is_said() {
    let said = |shape: ShapeBuilder| {
        let doc = one_page(letter().shape(shape));
        let (_, saved) = save(&doc);
        let copy = copy_diagram(&doc, 1, &[1]).expect("a copy");
        (words(&saved.written), saved.written.notes, copy.notes)
    };
    let sentence = "1 connector was saved with a straight or shortened route, because its route could not be written whole.";
    // A section past the rows that are read.
    let (sentences, notes, copied) = said(too_long(one_d(1, 5.0), 0));
    assert!(sentences.iter().any(|s| s == sentence), "{sentences:?} {notes:?}");
    assert_eq!(copied, ["1 connector was written with a straight or shortened route, because its route could not be written whole"]);
    // More points than a connector holds.
    let points: Vec<(f64, f64)> = (0..5_000).map(|i| (f64::from(i) / 5_000.0 * 4.0, if i % 2 == 0 { 0.0 } else { 0.5 })).collect();
    let (sentences, notes, _) = said(lines(one_d(1, 5.0), 0, &points));
    assert!(sentences.iter().any(|s| s == sentence), "{sentences:?} {notes:?}");
    // A route that was read whole is not said.
    let (sentences, notes, copied) = said(lines(one_d(1, 5.0), 0, &[(0.0, 0.0), (2.0, 0.5), (4.0, 0.0)]));
    assert!(!sentences.iter().any(|s| s.contains("route")), "{sentences:?} {notes:?}");
    assert!(copied.is_empty(), "{copied:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ glue to a line of no height

/// A line of no height, as DiaCraft draws one, takes glue to a point: the point's share of the box of the line on the page, and the end is where it was.
#[test]
fn glue_to_a_point_of_a_line_of_no_height_is_written() {
    // Along x from (1, 3) to (5, 3), and turned a quarter from (2, 1) up to (2, 5). The connection point is 1 in along the line.
    let flat = || flag(lines(one_d(1, 3.0), 0, &[(0.0, 0.0), (4.0, 0.0)]), 0, "NoFill");
    let quarter = std::f64::consts::FRAC_PI_2.to_string();
    let upright = [("BeginX", "2"), ("BeginY", "1"), ("EndX", "2"), ("EndY", "5"), ("PinX", "2"), ("Angle", quarter.as_str())]
        .into_iter()
        .fold(flat(), |line, (name, value)| line.cell(name, value));
    for (target, share, place) in [(flat(), ("0.25", "0"), (2.0, 3.0)), (upright, ("0", "0.75"), (2.0, 2.0))] {
        let target = target.row_cell("Connection", None, RowKey::Ix(0), "X", "1").row_cell("Connection", None, RowKey::Ix(0), "Y", "0");
        let from = flag(lines(one_d(2, 8.0), 0, &[(0.0, 0.0), (4.0, 0.0)]), 0, "NoFill")
            .cell("EndX", &place.0.to_string())
            .cell("EndY", &place.1.to_string());
        let mut doc = one_page(letter().shape(target).shape(from));
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.connects = Connects::from_vec(vec![Connect {
            from_sheet: 2,
            from_cell: Some("EndX".into()),
            from_part: Some(12),
            to_sheet: 1,
            to_cell: Some("Connections.X1".into()),
            to_part: Some(100),
            ..Connect::default()
        }]);
        let (xml, saved) = save(&doc);
        assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_glue_dropped"), "{:?}", saved.written.notes);
        let glued = (key_of(&xml, "s2", "entryX"), key_of(&xml, "s2", "entryY"));
        assert_eq!(glued, (Some(share.0.to_owned()), Some(share.1.to_owned())), "{}", style_of(&xml, "s2"));
        assert_eq!(attr(cell(&xml, "s2"), "target").as_deref(), Some("s1"), "{}", cell(&xml, "s2"));
        // Read back, the end is where it was, glued to a point the reader adds on the line.
        let back = reopen(&xml);
        let page = back.first_foreground_page().expect("a page");
        let shape = page.shapes.iter().nth(1).expect("the connector").id;
        let at = back.find_shape(Owner::Page(page.id), shape).expect("it");
        let res = Resolver::new(&back);
        let value = |name: &str| {
            let found = res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name)).expect("a cell");
            found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a number")
        };
        assert!((value("EndX") - place.0).abs() < 0.005 && (value("EndY") - place.1).abs() < 0.005, "{} {}", value("EndX"), value("EndY"));
        let line = page.shapes.iter().next().expect("the line").id;
        assert!(
            page.connects.iter().any(|c| c.from_sheet == shape && c.to_sheet == line && c.to_part == Some(100)),
            "{:?}",
            page.connects.iter().collect::<Vec<_>>()
        );
    }
}
