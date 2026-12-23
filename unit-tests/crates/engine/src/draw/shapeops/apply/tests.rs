use super::*;
use crate::draw::shapeops::runs::Seg;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn formula(s: &mut crate::Session, cell: &str) -> String {
    let answer = s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": cell})).unwrap();
    answer["formula"].as_str().unwrap().to_owned()
}

fn drawn_outline(s: &crate::Session) -> BezPath {
    let doc = s.document().unwrap();
    let picked = operand::validate(doc, 1, Op::Offset, &[1]).unwrap();
    let operands = operand::read(doc, Op::Offset, &picked, &mut Budget::new()).unwrap();
    let mut all = BezPath::new();
    for section in operands.iter().flat_map(|o| &o.sections) {
        for el in section.stroke.elements() {
            all.push(*el);
        }
    }
    all
}

fn assert_box(what: &str, path: &BezPath, want: (f64, f64, f64, f64), tolerance: f64) {
    let rect = path.bounding_box();
    let got = [rect.x0, rect.y0, rect.x1, rect.y1];
    let want = [want.0, want.1, want.2, want.3];
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() <= tolerance), "{what}: outline box is {got:?}, not {want:?}");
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

#[test]
fn a_line_that_touches_a_circle_is_cut_at_the_one_place_it_touches_on_every_side() {
    // Each path is cut where another touches it. The line is two pieces and the circle one, whichever side the line
    // touches, and the stretch where the two run closer than the sweep tells apart is no shape of its own.
    let sides =
        [("top", [0.0, 3.0], [4.0, 3.0]), ("bottom", [0.0, 1.0], [4.0, 1.0]), ("right", [3.0, 0.0], [3.0, 4.0]), ("left", [1.0, 0.0], [1.0, 4.0])];
    let mut pieces = Vec::new();
    for (side, from, to) in sides {
        let mut s = crate::Session::new();
        s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
        s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "ellipse", "points": [[1.0, 1.0], [3.0, 3.0]]})).unwrap();
        s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "line", "points": [from, to]})).unwrap();
        let made = s.execute("shape.trim", &serde_json::json!({"ids": [1, 2]})).unwrap();
        pieces.push((side, made["ids"].as_array().map_or(0, Vec::len)));
    }
    assert_eq!(pieces, [("top", 3), ("bottom", 3), ("right", 3), ("left", 3)], "the pieces of the circle and the line");
}

fn frame_shape(id: u32, width: f64, height: f64, pin: (f64, f64)) -> Shape {
    use diacraft_doc::{Links, Value};
    let constant = |n: f64| Cell::constant(Value::from_text(&format!("{n}")));
    let length = |n: f64| constant(n).with_unit("IN");
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, v) in [
        ("PinX", pin.0),
        ("PinY", pin.1),
        ("Width", width),
        ("Height", height),
        ("LocPinX", width / 2.0),
        ("LocPinY", height / 2.0),
        ("Angle", 0.0),
        ("FlipX", 0.0),
        ("FlipY", 0.0),
    ] {
        let cell = if matches!(name, "Angle" | "FlipX" | "FlipY") { constant(v) } else { length(v) };
        sheet.cells.insert(CellName::new(name), cell);
    }
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    shape.sheet = Arc::new(sheet);
    shape
}

fn closed_section(shape: &mut Shape, ix: u32, points: &[(f64, f64)]) {
    use diacraft_doc::{Row, Value};
    let constant = |n: f64| Cell::constant(Value::from_text(&format!("{n}")));
    let length = |n: f64| constant(n).with_unit("IN");
    let mut section = Section::new("Geometry", Some(ix));
    for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
        section.cells.insert(CellName::new(flag), constant(0.0));
    }
    let mut all: Vec<(f64, f64)> = points.to_vec();
    if let Some(first) = points.first() {
        all.push(*first);
    }
    for (i, (x, y)) in all.iter().enumerate() {
        let mut row =
            Row { ix: Some(u32::try_from(i + 1).unwrap()), row_type: Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" })), ..Row::default() };
        row.cells.insert(CellName::new("X"), length(*x));
        row.cells.insert(CellName::new("Y"), length(*y));
        section.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
}

fn star_shape() -> Shape {
    let n = 2_001_u32;
    let step = 1_000_u32;
    let points: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let k = (u64::from(step) * u64::from(i)) % u64::from(n);
            let angle = std::f64::consts::TAU * f64::from(u32::try_from(k).unwrap()) / f64::from(n);
            (5.0 + 5.0 * angle.cos(), 5.0 + 5.0 * angle.sin())
        })
        .collect();
    let mut shape = frame_shape(1, 10.0, 10.0, (5.0, 5.0));
    closed_section(&mut shape, 0, &points);
    shape
}

fn rectangle_shape(id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Shape {
    let (w, h) = (x1 - x0, y1 - y0);
    let mut shape = frame_shape(id, w, h, ((x0 + x1) / 2.0, (y0 + y1) / 2.0));
    closed_section(&mut shape, 0, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]);
    shape
}

fn document_of(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    let mut page = diacraft_doc::Page::new(1, "P");
    page.shapes = diacraft_doc::ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn asking_whether_an_operation_could_run_calls_no_sweep_and_running_one_does() {
    let star = document_of(vec![star_shape(), rectangle_shape(2, (4.0, 4.0, 6.0, 6.0))]);
    crate::tally::draw::reset();
    let before = crate::tally::draw::sweeps_called();
    for op in [Op::Union, Op::Intersect, Op::Fragment, Op::Subtract, Op::Combine] {
        assert_eq!(check(&star, 1, op, &[1, 2]), Ok(()), "{}", op.id());
        assert_eq!(crate::tally::draw::sweeps_called(), before, "{}", op.id());
    }
    let mut small = document_of(vec![rectangle_shape(1, (0.0, 0.0, 2.0, 2.0)), rectangle_shape(2, (1.0, 1.0, 3.0, 3.0))]);
    let made = run_with(&mut small, 1, Op::Union, &[1, 2], 10, &Args::default()).unwrap();
    assert_eq!(made.produced.len(), 1);
    assert!(crate::tally::draw::sweeps_called() > before, "{}", crate::tally::draw::sweeps_called());
}

#[test]
fn a_shape_with_ends_moves_after_a_subtract_wrote_its_geometry_again() {
    // An outline 4 by 2 inches whose box runs between its ends, as a wall's does, loses its last inch to a shape over its right end.
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [5.0, 3.0]]})).unwrap();
    let writes: Vec<serde_json::Value> = [
        ("BeginX", "1 in"),
        ("BeginY", "2 in"),
        ("EndX", "5 in"),
        ("EndY", "2 in"),
        ("PinX", "(BeginX+EndX)/2"),
        ("PinY", "(BeginY+EndY)/2"),
        ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", "Width/2"),
        ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ]
    .iter()
    .map(|(cell, formula)| serde_json::json!({"cell": cell, "formula": formula}))
    .collect();
    s.execute("sheet.set_cells", &serde_json::json!({"page": 1, "id": 1, "writes": writes})).unwrap();
    let held: Vec<String> = ["Width", "Height", "PinX", "PinY"].iter().map(|cell| formula(&mut s, cell)).collect();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[4.0, 0.0], [6.0, 4.0]]})).unwrap();
    s.execute("shape.subtract", &serde_json::json!({"ids": [1, 2]})).unwrap();
    for (cell, want) in ["Width", "Height", "PinX", "PinY"].iter().zip(&held) {
        assert_eq!(&formula(&mut s, cell), want, "{cell} holds the formula it held");
    }
    assert_box("the outline is what was left", &drawn_outline(&s), (1.0, 1.0, 4.0, 3.0), 1.0e-6);
    assert!((drawn_outline(&s).area().abs() - 6.0).abs() < 1.0e-6, "the outline covers what was left");
    let pin = |s: &mut crate::Session| {
        s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "PinX"})).unwrap()["value"].as_f64().unwrap()
    };
    let before = pin(&mut s);
    let outline_before = drawn_outline(&s).bounding_box();
    s.execute("shape.move", &serde_json::json!({"page": 1, "ids": [1], "dx": 1.0, "dy": 0.0})).unwrap();
    let went = pin(&mut s) - before;
    assert!((went - 1.0).abs() < 1.0e-9, "the pin goes with a move of one inch, and went {went}");
    let outline_after = drawn_outline(&s).bounding_box();
    assert!(
        (outline_after.x0 - outline_before.x0 - 1.0).abs() < 1.0e-6
            && (outline_after.x1 - outline_before.x1 - 1.0).abs() < 1.0e-6
            && (outline_after.y0 - outline_before.y0).abs() < 1.0e-6
            && (outline_after.y1 - outline_before.y1).abs() < 1.0e-6,
        "the drawn outline moves by one inch: {outline_before:?} to {outline_after:?}"
    );
}

#[test]
fn a_shape_with_ends_moves_after_a_fit_curve_wrote_its_geometry_again() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    let points: Vec<[f64; 2]> = (0..36)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / 36.0;
            [3.0 + 2.0 * a.cos(), 2.0 + a.sin()]
        })
        .collect();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "pencil", "points": points, "close": true, "tolerance": 0.0001})).unwrap();
    let writes: Vec<serde_json::Value> = [
        ("BeginX", "1 in"),
        ("BeginY", "2 in"),
        ("EndX", "5 in"),
        ("EndY", "2 in"),
        ("PinX", "(BeginX+EndX)/2"),
        ("PinY", "(BeginY+EndY)/2"),
        ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", "Width/2"),
        ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ]
    .iter()
    .map(|(cell, formula)| serde_json::json!({"cell": cell, "formula": formula}))
    .collect();
    s.execute("sheet.set_cells", &serde_json::json!({"page": 1, "id": 1, "writes": writes})).unwrap();
    let held: Vec<String> = ["Width", "Height", "PinX", "PinY"].iter().map(|cell| formula(&mut s, cell)).collect();
    let before = drawn_outline(&s).bounding_box();
    let made = s.execute("shape.fit_curve", &serde_json::json!({"ids": [1], "tolerance": 0.02, "flags": 2})).unwrap();
    assert_eq!(made["changed"], serde_json::json!([1]), "the fit changes the shape");
    for (cell, want) in ["Width", "Height", "PinX", "PinY"].iter().zip(&held) {
        assert_eq!(&formula(&mut s, cell), want, "{cell} holds the formula it held");
    }
    let after = drawn_outline(&s).bounding_box();
    assert!(
        (after.x0 - before.x0).abs() <= 0.02
            && (after.y0 - before.y0).abs() <= 0.02
            && (after.x1 - before.x1).abs() <= 0.02
            && (after.y1 - before.y1).abs() <= 0.02,
        "the drawn outline stays where it was: {before:?} to {after:?}"
    );
    let pin = |s: &mut crate::Session| {
        s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "PinX"})).unwrap()["value"].as_f64().unwrap()
    };
    let pin_before = pin(&mut s);
    s.execute("shape.move", &serde_json::json!({"page": 1, "ids": [1], "dx": 1.0, "dy": 0.0})).unwrap();
    let went = pin(&mut s) - pin_before;
    assert!((went - 1.0).abs() < 1.0e-9, "the pin goes with a move of one inch, and went {went}");
    let moved = drawn_outline(&s).bounding_box();
    assert!(
        (moved.x0 - after.x0 - 1.0).abs() <= 0.02
            && (moved.x1 - after.x1 - 1.0).abs() <= 0.02
            && (moved.y0 - after.y0).abs() <= 0.02
            && (moved.y1 - after.y1).abs() <= 0.02,
        "the drawn outline moves by one inch: {after:?} to {moved:?}"
    );
}
