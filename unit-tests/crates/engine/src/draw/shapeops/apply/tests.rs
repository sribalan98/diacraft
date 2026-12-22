use super::*;
use crate::draw::shapeops::runs::Seg;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

#[test]
fn a_piece_of_runs_is_the_box_that_holds_them_and_a_point_a_sliver_and_a_number_that_is_not_one_make_none() {
    let line = |a: (f64, f64), b: (f64, f64)| Run { start: p(a.0, a.1), segs: vec![Seg::Line(p(b.0, b.1))] };
    let piece = piece_of_runs(&[line((1.0, 1.0), (4.0, 3.0))]).unwrap().unwrap();
    assert_eq!((piece.frame.min, piece.frame.width, piece.frame.height), (p(1.0, 1.0), 3.0, 2.0));
    assert_eq!(piece.sections.len(), 1);
    // Two runs in one box, a section each.
    let two = piece_of_runs(&[line((0.0, 0.0), (1.0, 0.0)), line((5.0, 5.0), (6.0, 7.0))]).unwrap().unwrap();
    assert_eq!((two.frame.width, two.frame.height, two.sections.len()), (6.0, 7.0, 2));
    // Nothing: no run, a run of no segment, a run shorter than 1E-5, and a number that is not a number.
    assert!(piece_of_runs(&[]).unwrap().is_none());
    assert!(piece_of_runs(&[Run { start: p(1.0, 1.0), segs: vec![] }]).unwrap().is_none());
    assert!(piece_of_runs(&[line((1.0, 1.0), (1.000_001, 1.0))]).unwrap().is_none(), "shorter than a hundred-thousandth");
    assert!(piece_of_runs(&[line((1.0, 1.0), (1.000_02, 1.0))]).unwrap().is_some(), "longer than it");
    for bad in [
        line((1.0, 1.0), (f64::NAN, 1.0)),
        line((1.0, 1.0), (f64::INFINITY, 1.0)),
        line((f64::NAN, 1.0), (4.0, 3.0)),
        line((-1.0e308, 0.0), (1.0e308, 1.0)),
    ] {
        let Err(error) = piece_of_runs(&[bad]) else { panic!("refused") };
        assert!(!error.bad_params && (error.message.contains("not finite") || error.message.contains("too large")), "{error:?}");
    }
}

#[test]
fn a_closed_run_takes_the_fill_and_an_open_one_does_not() {
    let open = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(2.0, 0.0)), Seg::Line(p(2.0, 1.0))] };
    let closed = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(2.0, 0.0)), Seg::Line(p(2.0, 1.0)), Seg::Line(p(0.0, 0.0))] };
    let piece = piece_of_runs(&[open, closed]).unwrap().unwrap();
    let no_fill = |k: usize| piece.sections.get(k).and_then(|s| s.cells.get("NoFill")).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!((no_fill(0).as_deref(), no_fill(1).as_deref()), (Some("1"), Some("0")), "R11");
}

#[test]
fn a_box_is_a_corner_and_two_sides_that_are_numbers() {
    assert!(is_box(&Rect::new(0.0, 0.0, 3.0, 2.0)));
    assert!(is_box(&Rect::new(-1.0e300, -1.0e300, -1.0e300, 0.0)), "a flat box is a box");
    assert!(!is_box(&Rect::new(f64::NAN, 0.0, 3.0, 2.0)));
    assert!(!is_box(&Rect::new(0.0, f64::NAN, 3.0, 2.0)));
    assert!(!is_box(&Rect::new(0.0, 0.0, f64::INFINITY, 2.0)));
    assert!(!is_box(&Rect::new(0.0, 0.0, 3.0, f64::NEG_INFINITY)));
    assert!(!is_box(&Rect::new(-1.0e308, 0.0, 1.0e308, 2.0)), "a side that overflows");
    assert!(!is_box(&Rect::new(0.0, -1.0e308, 3.0, 1.0e308)));
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the run index is within MAX_SECTIONS_PER_SHEET, exact in f64")]
fn a_piece_of_more_runs_than_a_shape_holds_sections_is_refused_in_words() {
    let runs: Vec<Run> = (0..=MAX_SECTIONS_PER_SHEET).map(|k| Run { start: p(k as f64, 0.0), segs: vec![Seg::Line(p(k as f64, 1.0))] }).collect();
    let Err(error) = piece_of_runs(&runs) else { panic!("refused") };
    assert!(!error.bad_params && error.message.contains("a shape holds at most"), "{error:?}");
    assert!(piece_of_runs(&runs[..MAX_SECTIONS_PER_SHEET]).unwrap().is_some(), "the most a shape holds is made");
}

/// A circle of radius 1 as 36 lines, at the page's point `at`, as a shape of constants.
fn circle_shape(id: u32, at: (f64, f64)) -> Shape {
    use diacraft_doc::{Links, Row, Value};
    let constant = |n: f64| Cell::constant(Value::from_text(&format!("{n}")));
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, v) in [
        ("PinX", at.0),
        ("PinY", at.1),
        ("Width", 2.0),
        ("Height", 2.0),
        ("LocPinX", 1.0),
        ("LocPinY", 1.0),
        ("Angle", 0.0),
        ("FlipX", 0.0),
        ("FlipY", 0.0),
    ] {
        sheet.cells.insert(CellName::new(name), constant(v));
    }
    let mut section = Section::new("Geometry", Some(0));
    for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
        section.cells.insert(CellName::new(flag), constant(0.0));
    }
    for i in 0..=36_u32 {
        let a = f64::from(i % 36) * 10.0_f64.to_radians();
        let mut row = Row { ix: Some(i + 1), row_type: Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" })), ..Row::default() };
        row.cells.insert(CellName::new("X"), constant(1.0 + a.cos()));
        row.cells.insert(CellName::new("Y"), constant(1.0 + a.sin()));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    shape.sheet = Arc::new(sheet);
    shape
}

fn page_of_circles(n: u32) -> Document {
    let mut doc = Document::empty();
    let mut page = diacraft_doc::Page::new(1, "P");
    let shapes = (1..=n).map(|id| Arc::new(circle_shape(id, (f64::from(id % 20) * 3.0, f64::from(id / 20) * 3.0)))).collect();
    page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn a_section_that_takes_a_free_number_stands_in_the_order_of_the_numbers() {
    // `Geometry` sections are numbered upward in a sheet: a drawing that lists them otherwise is warned of when it is opened.
    let mut doc = page_of_circles(1);
    let shape = shape_mut(&mut doc, 1, &[0]).unwrap();
    for ix in [1, 2] {
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(Section::new("Geometry", Some(ix))));
    }
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
    replace_geometry(&mut doc, 1, &at, &BTreeSet::from([1]), &BTreeSet::new(), 1, &|_, ix| Section::new("Geometry", Some(ix))).unwrap();
    let kept = shape_mut(&mut doc, 1, &[0]).unwrap();
    let numbers: Vec<Option<u32>> = kept.sheet.sections.iter().map(|s| s.ix).collect();
    assert_eq!(numbers, [Some(0), Some(1), Some(2)]);
}

#[test]
fn a_deleted_section_stands_in_the_order_of_the_numbers() {
    let mut doc = page_of_circles(1);
    let shape = shape_mut(&mut doc, 1, &[0]).unwrap();
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.clear();
    sheet.sections.push(Arc::new(Section::new("Geometry", Some(2))));
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
    let inherited = BTreeSet::from([0, 1]);
    replace_geometry(&mut doc, 1, &at, &inherited, &inherited, 0, &|_, ix| Section::new("Geometry", Some(ix))).unwrap();
    let kept = shape_mut(&mut doc, 1, &[0]).unwrap();
    let sections: Vec<(Option<u32>, bool)> = kept.sheet.sections.iter().map(|s| (s.ix, s.del)).collect();
    assert_eq!(sections, [(Some(0), true), (Some(1), true), (Some(2), false)]);
}

#[test]
fn fit_curve_of_every_shape_of_a_page_walks_the_page_a_few_times_and_recalculates_twice_whatever_the_number_of_shapes() {
    // Counted, not timed: the shapes are found by the walks of the page (a visit to each shape of it, a few times over) and the page is recalculated twice (the rows and
    // the sizes, then the pins), not a walk and two recalculations for each shape, which was the product of the shapes and the page (87 s for 4,096 circles).
    for n in [10_u32, 40, 160] {
        let mut doc = page_of_circles(n);
        let ids: Vec<u32> = (1..=n).collect();
        crate::tally::draw::reset();
        crate::tally::draw::reset();
        let args = Args { tolerance: 0.02, flags: Args::DO_CIRCLES, ..Args::default() };
        let made = run_with(&mut doc, 1, Op::FitCurve, &ids, 10_000, &args).unwrap();
        assert_eq!(made.changed.len(), n as usize, "every circle is fitted");
        let walked = crate::tally::draw::nodes_walked();
        let settles = crate::tally::draw::settles();
        assert!(walked <= 4 * n as usize, "{walked} visits for {n} shapes on a page of {n}");
        assert_eq!(settles, 2, "the rows and sizes, then the pins");
    }
}

#[test]
fn a_check_of_offset_and_fit_curve_reads_the_first_rows_of_each_shape_and_no_more() {
    // Counted, not timed: each shape here is a `MoveTo` and 36 `LineTo`s, and the scan for a shown path stops at the second row, so the rows looked at are two for each
    // shape and not thirty-seven, however many shapes there are, and the shapes are not built (the reading that the check was before looked at, and built from, every row).
    for n in [10_u32, 40, 160] {
        let doc = page_of_circles(n);
        let ids: Vec<u32> = (1..=n).collect();
        for op in [Op::Offset, Op::FitCurve] {
            crate::tally::draw::reset();
            assert_eq!(check(&doc, 1, op, &ids), Ok(()), "{}", op.id());
            assert_eq!(crate::tally::draw::path_rows_scanned(), 2 * n as usize, "{} on {n} shapes", op.id());
        }
    }
}
