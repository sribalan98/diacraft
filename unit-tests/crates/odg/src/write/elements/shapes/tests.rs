use super::*;

/// The side middles in the order the reader gives every shape (top, left, bottom, right) and four listed glue points, as the vector lists them.
const MIDDLES: [(f64, f64); 4] = [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)];

/// What the writer writes natively of a new shape's style cells: the edit, the attributes it comes to, and the names of the cells written. **A cell the
/// writer cannot say as a style attribute is left out and is tier 2** (a formula, a pattern of 2 or more, a colour in capitals, a cell no attribute stands
/// for), and so is every cell of the group it is written with (the four margins, the line ends) when one of them cannot be written.
fn native_style(sheet: &Sheet, allowed: &[&str]) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    native_style_as(sheet, allowed, false, true)
}

/// The number of an id: `id` and one to eighteen ASCII digits, and nothing else has one; the number is the digits' own, whatever zeros lead them.
#[test]
fn an_id_has_a_number_when_it_is_id_and_one_to_eighteen_digits() {
    for (id, number) in [("id0", 0), ("id1", 1), ("id007", 7), ("id12", 12), ("id999999999999999999", 999_999_999_999_999_999)] {
        assert_eq!(id_number(id), Some(number), "{id}");
    }
    for id in [
        "",
        "id",
        "i",
        "d1",
        "ID1",
        "id-1",
        "id+1",
        "id1a",
        "id 1",
        "id\u{0661}",
        "xid1",
        "id1000000000000000000",
        "id00000000000000000001",
        "1",
        "other",
    ] {
        assert_eq!(id_number(id), None, "{id:?}");
    }
}

/// A row of the cells `cells`, each a constant, or with the formula it is given, and the type `kind`.
fn row(kind: &str, cells: &[(&str, Option<&str>, &str)]) -> diacraft_doc::Row {
    let mut r = diacraft_doc::Row { row_type: Some(std::sync::Arc::from(kind)), ..diacraft_doc::Row::default() };
    for (name, formula, value) in cells {
        r.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::read(*formula, Some(value), None, None, &mut 1_000));
    }
    r
}

/// A sheet that holds the geometry sections `sections`, each of the rows it is given.
fn sheet_of(sections: Vec<(Option<u32>, Vec<diacraft_doc::Row>)>) -> Sheet {
    let mut sheet = Sheet::default();
    for (ix, rows) in sections {
        let mut section = diacraft_doc::Section::new("Geometry", ix);
        for r in rows {
            section.rows.push(std::sync::Arc::new(r));
        }
        sheet.sections.push(std::sync::Arc::new(section));
    }
    sheet
}

/// A new shape's style cell that the attributes cannot say is left out (it is tier 2), and the cells it is written with go with it only when they are a group:
/// a dashed line leaves the colour and the margins written; a margin that is no length takes the four margins; a line end that is no number takes its size.
#[test]
fn a_style_cell_a_new_shape_cannot_write_takes_with_it_only_the_cells_of_its_group() {
    let sheet = |cells: &[(&str, &str, Option<&str>)]| {
        let mut s = Sheet::default();
        for (name, value, unit) in cells {
            s.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::read(None, Some(value), *unit, None, &mut 1_000));
        }
        s
    };
    let names = |cells: &[(&str, &str, Option<&str>)]| {
        let (_, _, mut names) = native_style(&sheet(cells), &[]);
        names.sort_unstable();
        names
    };
    let margins = [
        ("TopMargin", "0.1", Some("IN")),
        ("BottomMargin", "0.1", Some("IN")),
        ("LeftMargin", "0.1", Some("IN")),
        ("RightMargin", "0.1", Some("IN")),
    ];
    // A custom pattern (254, which the table has no row for) is left out, and the colour and the margins beside it are written.
    let mut with_custom = vec![("LinePattern", "254", None), ("LineColor", "#aabbcc", None)];
    with_custom.extend(margins);
    assert_eq!(names(&with_custom), ["BottomMargin", "LeftMargin", "LineColor", "RightMargin", "TopMargin"]);
    let (edit, ..) = native_style(&sheet(&with_custom), &[]);
    assert_eq!(edit.margins.len(), 4, "the margins are written whole");
    // A pattern of the table is a dash of DiaCraft's own, written with them.
    let mut with_dash = vec![("LinePattern", "2", None), ("LineColor", "#aabbcc", None)];
    with_dash.extend(margins);
    assert_eq!(names(&with_dash), ["BottomMargin", "LeftMargin", "LineColor", "LinePattern", "RightMargin", "TopMargin"]);
    // A margin that is no length takes the other three with it, and the colour stays.
    assert_eq!(names(&[("TopMargin", "abc", None), ("LeftMargin", "0.1", Some("IN")), ("LineColor", "#aabbcc", None)]), ["LineColor"]);
    // A line end that is no number takes its size with it, and the colour stays.
    assert_eq!(names(&[("BeginArrow", "2000", None), ("BeginArrowSize", "2", None), ("LineColor", "#aabbcc", None)]), ["LineColor"]);
}

/// The four connection rows the reader gives a rectangle are the side middles, with the directions and the type 0 where they are said, and a row that says
/// anything else is not those: each part of a direction's cell by itself.
#[test]
fn the_four_side_middles_are_the_rows_with_their_shares_and_directions_and_nothing_else() {
    let sheet = four_row_sheet;
    assert!(standard_connection(&sheet(&|_, _| {})), "with the directions and the type");
    assert!(
        standard_connection(&sheet(&|_, r| {
            for name in ["DirX", "DirY", "Type"] {
                r.cells.remove(name);
            }
        })),
        "the shares alone"
    );
    for (what, sheet) in broken_four_row_sheets() {
        assert!(!standard_connection(&sheet), "{what}");
    }
    assert!(!standard_connection(&Sheet::default()), "no connection section");
    let mut three = sheet(&|_, _| {});
    if let Some(section) = three.sections.first_mut() {
        std::sync::Arc::make_mut(section).rows.pop();
    }
    assert!(!standard_connection(&three), "three rows");
}

fn connection_cell(formula: Option<&str>, value: &str) -> diacraft_doc::Cell {
    diacraft_doc::Cell::read(formula, Some(value), None, None, &mut 1_000)
}

/// The sheet of four rows, each given by `edit` (the row's number and the row to change).
fn four_row_sheet(edit: &dyn Fn(usize, &mut diacraft_doc::Row)) -> Sheet {
    type Share<'a> = (Option<&'a str>, &'a str);
    let shares: [(Share<'_>, Share<'_>); 4] = [
        ((Some("Width*0.5"), "1"), (Some("Height"), "2")),
        ((None, "0"), (Some("Height*0.5"), "1")),
        ((Some("Width*0.5"), "1"), (None, "0")),
        ((Some("Width"), "2"), (Some("Height*0.5"), "1")),
    ];
    let directions = [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
    let mut section = diacraft_doc::Section::new("Connection", None);
    for (at, ((x, y), (dx, dy))) in shares.iter().zip(directions).enumerate() {
        let mut row = diacraft_doc::Row::default();
        row.cells.insert(diacraft_doc::CellName::new("X"), connection_cell(x.0, x.1));
        row.cells.insert(diacraft_doc::CellName::new("Y"), connection_cell(y.0, y.1));
        row.cells.insert(diacraft_doc::CellName::new("DirX"), connection_cell(None, &dx.to_string()));
        row.cells.insert(diacraft_doc::CellName::new("DirY"), connection_cell(None, &dy.to_string()));
        row.cells.insert(diacraft_doc::CellName::new("Type"), connection_cell(None, "0"));
        edit(at, &mut row);
        section.rows.push(std::sync::Arc::new(row));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(std::sync::Arc::new(section));
    sheet
}

fn put_connection_cell(row: &mut diacraft_doc::Row, name: &str, c: diacraft_doc::Cell) {
    drop(row.cells.insert(diacraft_doc::CellName::new(name), c));
}

fn broken_four_row_sheets() -> Vec<(&'static str, Sheet)> {
    let sheet = four_row_sheet;
    let mut extra = connection_cell(None, "0");
    extra.extra = Some(std::sync::Arc::new(diacraft_doc::CellExtra { text: Some(std::sync::Arc::from("t")), ..diacraft_doc::CellExtra::default() }));
    vec![
        (
            "a direction with a formula",
            sheet(&|at, r| {
                if at == 0 {
                    put_connection_cell(r, "DirY", connection_cell(Some("1*1"), "1"))
                }
            }),
        ),
        (
            "a direction with content",
            sheet(&|at, r| {
                if at == 1 {
                    put_connection_cell(r, "DirY", {
                        let mut c = extra.clone();
                        c.value = Some(diacraft_doc::Value::from_text("0"));
                        c
                    })
                }
            }),
        ),
        (
            "a direction of another value in x",
            sheet(&|at, r| {
                if at == 3 {
                    put_connection_cell(r, "DirX", connection_cell(None, "-1"))
                }
            }),
        ),
        (
            "a direction of another value in y",
            sheet(&|at, r| {
                if at == 0 {
                    put_connection_cell(r, "DirY", connection_cell(None, "-1"))
                }
            }),
        ),
        (
            "a type that is not 0",
            sheet(&|at, r| {
                if at == 2 {
                    put_connection_cell(r, "Type", connection_cell(None, "1"))
                }
            }),
        ),
        (
            "a type with a formula",
            sheet(&|at, r| {
                if at == 2 {
                    put_connection_cell(r, "Type", connection_cell(Some("0*1"), "0"))
                }
            }),
        ),
        (
            "a cell the reader does not give",
            sheet(&|at, r| {
                if at == 1 {
                    put_connection_cell(r, "Foo", connection_cell(None, "0"))
                }
            }),
        ),
        (
            "a share that is another",
            sheet(&|at, r| {
                if at == 3 {
                    put_connection_cell(r, "Y", connection_cell(Some("Height*0.25"), "0.5"))
                }
            }),
        ),
    ]
}

/// The outline the reader gives a line is one section numbered 0 of a move to the origin and a line along the frame, and each part of that by itself is what
/// makes another outline not one.
#[test]
fn the_outline_of_a_line_is_one_section_of_a_move_to_the_origin_and_a_line_along_the_frame() {
    let start = || row("MoveTo", &[("X", None, "0"), ("Y", None, "0")]);
    let end = || row("LineTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0")]);
    assert!(is_line_outline(&sheet_of(vec![(Some(0), vec![start(), end()])])));
    // A section of another name beside it is not a geometry section and does not count.
    let mut beside = sheet_of(vec![(Some(0), vec![start(), end()])]);
    beside.sections.push(std::sync::Arc::new(diacraft_doc::Section::new("User", None)));
    assert!(is_line_outline(&beside));
    let not_a_line: Vec<(&str, Sheet)> = vec![
        ("no section", sheet_of(vec![])),
        ("two sections", sheet_of(vec![(Some(0), vec![start(), end()]), (Some(1), vec![start(), end()])])),
        ("another index", sheet_of(vec![(Some(1), vec![start(), end()])])),
        ("no index", sheet_of(vec![(None, vec![start(), end()])])),
        ("one row", sheet_of(vec![(Some(0), vec![start()])])),
        ("three rows", sheet_of(vec![(Some(0), vec![start(), end(), end()])])),
        ("the first is no move", sheet_of(vec![(Some(0), vec![row("LineTo", &[("X", None, "0"), ("Y", None, "0")]), end()])])),
        ("the second is no line", sheet_of(vec![(Some(0), vec![start(), row("MoveTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0")])])])),
        ("a start off the origin in x", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", None, "1"), ("Y", None, "0")]), end()])])),
        ("a start off the origin in y", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", None, "0"), ("Y", None, "1")]), end()])])),
        ("a start x that is a formula", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("0*1"), "0"), ("Y", None, "0")]), end()])])),
        (
            "an end that is not along the frame",
            sheet_of(vec![(Some(0), vec![start(), row("LineTo", &[("X", Some("Width*2"), "1"), ("Y", None, "0")])])]),
        ),
        ("an end off the frame in y", sheet_of(vec![(Some(0), vec![start(), row("LineTo", &[("X", Some("Width*1"), "1"), ("Y", None, "1")])])])),
        ("a cell more in the start", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", None, "0"), ("Y", None, "0"), ("Z", None, "0")]), end()])])),
        (
            "a cell more in the end",
            sheet_of(vec![(Some(0), vec![start(), row("LineTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0"), ("Z", None, "0")])])]),
        ),
    ];
    for (what, sheet) in not_a_line {
        assert!(!is_line_outline(&sheet), "{what}");
    }
    // A cell of the section's own is no line's.
    let mut flagged = sheet_of(vec![(Some(0), vec![start(), end()])]);
    if let Some(section) = flagged.sections.first_mut() {
        std::sync::Arc::make_mut(section)
            .cells
            .insert(diacraft_doc::CellName::new("NoFill"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
    }
    assert!(!is_line_outline(&flagged), "a flag of the section");
}

/// A drawn line's rows are the line between its ends as well, whatever flags its section holds: `Width*0` for the first `X`, and nothing else of them may differ.
#[test]
fn the_rows_of_a_drawn_line_are_the_line_between_its_ends_and_each_part_of_them_by_itself_makes_another_outline() {
    let start = || row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", None, "0")]);
    let end = || row("LineTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0")]);
    let flagged = |name: &str| {
        let mut sheet = sheet_of(vec![(Some(0), vec![start(), end()])]);
        if let Some(section) = sheet.sections.first_mut() {
            std::sync::Arc::make_mut(section)
                .cells
                .insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
        }
        sheet
    };
    assert!(is_drawn_line_outline(&sheet_of(vec![(Some(0), vec![start(), end()])])));
    assert!(is_drawn_line_outline(&flagged("NoFill")));
    assert!(!is_drawn_line_outline(&flagged("Width")), "a cell that is no flag");
    let not_it: Vec<(&str, Sheet)> = vec![
        ("two sections", sheet_of(vec![(Some(0), vec![start(), end()]), (Some(1), vec![start(), end()])])),
        ("three rows", sheet_of(vec![(Some(0), vec![start(), end(), end()])])),
        ("the reader's own start", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", None, "0"), ("Y", None, "0")]), end()])])),
        ("a start along the frame", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0.5"), "1"), ("Y", None, "0")]), end()])])),
        ("a start off the chord", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", None, "1")]), end()])])),
        (
            "a Y that is a formula",
            sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", Some("Height*0"), "0")]), end()])]),
        ),
        ("an arc", sheet_of(vec![(Some(0), vec![start(), row("ArcTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0")])])])),
    ];
    for (what, sheet) in not_it {
        assert!(!is_drawn_line_outline(&sheet), "{what}");
    }
}

/// A new picture is a foreign shape that holds a picture: a foreign shape with no picture (an object that shows none), a foreign shape with no foreign data and a
/// shape of another kind that holds one are none.
#[test]
fn a_new_picture_is_a_foreign_shape_that_holds_a_picture_and_nothing_else_is() {
    let media = || {
        std::sync::Arc::new(diacraft_doc::Media { part: "p".into(), content_type: "image/png".into(), bytes: std::sync::Arc::from(&b"\x89PNG"[..]) })
    };
    let with = |kind: diacraft_doc::ShapeType, picture: Option<std::sync::Arc<diacraft_doc::Media>>| {
        let mut shape = diacraft_doc::Shape::new(1);
        shape.kind = kind;
        shape.foreign = picture.map(|p| std::sync::Arc::new(diacraft_doc::ForeignData { picture: Some(p), ..diacraft_doc::ForeignData::default() }));
        shape
    };
    assert!(is_new_picture(&with(diacraft_doc::ShapeType::Foreign, Some(media()))));
    assert!(!is_new_picture(&with(diacraft_doc::ShapeType::Shape, Some(media()))), "a shape of another kind that holds one");
    assert!(!is_new_picture(&with(diacraft_doc::ShapeType::Foreign, None)), "foreign, with no foreign data");
    let mut no_picture = with(diacraft_doc::ShapeType::Foreign, Some(media()));
    no_picture.foreign = Some(std::sync::Arc::new(diacraft_doc::ForeignData::default()));
    assert!(!is_new_picture(&no_picture), "foreign data that holds no picture");
}

#[test]
fn the_name_the_check_reads_back_is_the_attribute_written() {
    for name in ["x", "y", "width", "height", "x1", "y1", "x2", "y2", "d", "z-index"] {
        assert_eq!(static_name(name), name);
    }
}

/// A sheet whose `Connection` section holds one row for each of `shares` (the `X` share of the width and the `Y` share of the height), numbered from 0.
fn connection_sheet(shares: &[(f64, f64)]) -> Sheet {
    let cell = |formula: &str, value: &str| diacraft_doc::Cell::read(Some(formula), Some(value), None, None, &mut 1_000);
    let mut section = diacraft_doc::Section::new("Connection", None);
    for (at, (x, y)) in shares.iter().enumerate() {
        let mut row = diacraft_doc::Row { ix: u32::try_from(at).ok(), ..diacraft_doc::Row::default() };
        row.cells.insert(diacraft_doc::CellName::new("X"), cell(&format!("Width*{x}"), &x.to_string()));
        row.cells.insert(diacraft_doc::CellName::new("Y"), cell(&format!("Height*{y}"), &y.to_string()));
        section.rows.push(std::sync::Arc::new(row));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(std::sync::Arc::new(section));
    sheet
}

/// A geometry that lists `n` points and says nowhere they are.
fn count(n: usize) -> Listed {
    Listed { count: n, shares: None }
}

/// How many points a geometry lists ([`super::listed_glue_points`]'s count).
fn listed_glue_points(el: &diacraft_doc::RawElement) -> usize {
    super::listed_glue_points(el).count
}

/// **A shape that writes the geometry its file held has the numbering its file had**: the four standard rows and the listed points from row 4 (the reader's numbering),
/// or the listed points from row 0 when the style said so. A shape that makes its geometry from the rows numbers them as its own when it writes them so, as before.
#[test]
fn a_shape_that_writes_its_files_geometry_is_numbered_as_its_rows_say() {
    // The side middles, and four more points listed after them (the same places, which a shape may list as well as any).
    let beside_middles: Vec<(f64, f64)> = MIDDLES.iter().chain(MIDDLES.iter()).copied().collect();
    // The four standard rows and four listed ones: the reader's numbering when the geometry lists four.
    assert!(!rows_are_own(&connection_sheet(&beside_middles), Some(&count(4))), "4 + 4 rows, the file lists 4: glue id g is row g");
    // Four rows and four listed points: the style said `own`, whatever the rows are (here the side middles too).
    assert!(rows_are_own(&connection_sheet(&MIDDLES), Some(&count(4))), "4 rows, the file lists 4: glue id 4 + r is row r");
    assert!(rows_are_own(&connection_sheet(&[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0)]), Some(&count(3))));
    // A geometry that lists none has no rows of its own to number.
    assert!(!rows_are_own(&connection_sheet(&MIDDLES), Some(&count(0))));
    // The geometry made from the rows: own when the rows are not the four standard ones and can be written, as before.
    assert!(rows_are_own(&connection_sheet(&beside_middles), None), "4 + 4 rows are written as the geometry's own points");
    assert!(!rows_are_own(&connection_sheet(&MIDDLES), None), "the four standard rows are nothing to write");
}

/// **A shape of *k* listed points whose rows start with them is numbered as its own after the session added rows**: the count alone took a doubled shape (more rows than the *k*
/// it lists) for one that has the four standard rows first, and dropped its marker and numbered its connectors' glue the other way. The geometry's own places say which: the first rows are
/// them in place, and the rows 4 on are not.
#[test]
fn a_shape_whose_first_rows_are_the_listed_points_is_its_own_whatever_rows_the_session_added() {
    // The geometry lists the four side middles and two points on the top, in the view box 21600 square: the places as shares, y from the bottom.
    let geometry = diacraft_doc::RawElement {
        name: std::sync::Arc::from("draw:enhanced-geometry"),
        attrs: diacraft_doc::RawAttrs::from_pairs([
            ("svg:viewBox", "0 0 21600 21600"),
            ("draw:glue-points", "10800 0 0 10800 10800 21600 21600 10800 5400 0 16200 0"),
        ]),
        children: Vec::new(),
    };
    let listed = listed_glue_points_of(&geometry);
    assert_eq!((listed.count, listed.shares.as_ref().map(Vec::len)), (6, Some(6)));
    let six: Vec<(f64, f64)> = vec![(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5), (0.25, 1.0), (0.75, 1.0)];
    assert!(rows_are_own(&connection_sheet(&six), Some(&listed)), "the six rows are the six listed points");
    let mut more = six.clone();
    more.extend([(0.0, 0.25), (0.0, 0.75)]);
    assert!(rows_are_own(&connection_sheet(&more), Some(&listed)), "a doubling added two rows: the first six are still the listed points");
    // Four standard rows first, then the listed points: not its own, however many rows the session added after.
    let mut beside: Vec<(f64, f64)> = MIDDLES.to_vec();
    beside.extend(six.iter().copied());
    assert!(!rows_are_own(&connection_sheet(&beside), Some(&listed)), "the listed points are rows 4 on");
    beside.push((0.5, 0.25));
    assert!(!rows_are_own(&connection_sheet(&beside), Some(&listed)), "and a row more is still the reader's numbering");
    // A geometry that says its points as anything but plain numbers is judged by the count alone.
    let parametric = diacraft_doc::RawElement {
        attrs: diacraft_doc::RawAttrs::from_pairs([("svg:viewBox", "0 0 21600 21600"), ("draw:glue-points", "$0 0 0 10800 10800 21600")]),
        ..geometry.clone()
    };
    assert!(!rows_are_own(&connection_sheet(&more), Some(&listed_glue_points_of(&parametric))));
}

/// The same as [`listed_glue_points`], keeping where the points are.
fn listed_glue_points_of(el: &diacraft_doc::RawElement) -> Listed {
    super::listed_glue_points(el)
}

#[test]
fn the_glue_points_a_geometry_lists_are_its_pairs_of_numbers() {
    let geometry = |attrs: &[(&str, &str)]| diacraft_doc::RawElement {
        name: std::sync::Arc::from("draw:enhanced-geometry"),
        attrs: diacraft_doc::RawAttrs::from_pairs(attrs.iter().copied()),
        children: Vec::new(),
    };
    assert_eq!(listed_glue_points(&geometry(&[("draw:glue-points", "10800 0 0 10800 10800 21600 21600 10800")])), 4);
    assert_eq!(
        listed_glue_points(&geometry(&[("draw:glue-point-leaving-directions", "0 90"), ("x:glue-points", "1 2 3")])),
        1,
        "by the local name, and a pair is two numbers"
    );
    assert_eq!(listed_glue_points(&geometry(&[("draw:glue-point-leaving-directions", "0 90")])), 0);
    assert_eq!(listed_glue_points(&geometry(&[])), 0);
}

/// **The points a geometry lists that the reader makes rows of**: none for a geometry the reader stops at before it reads them, a fontwork or a view box with no
/// width or height (the shape has the four standard rows, and the points it lists make none, so the rows are not "the listed points from row 0"); the pairs of numbers for any other.
#[test]
fn the_points_of_a_geometry_the_reader_stops_at_before_its_glue_points_are_none() {
    let geometry = |attrs: &[(&str, &str)]| diacraft_doc::RawElement {
        name: std::sync::Arc::from("draw:enhanced-geometry"),
        attrs: diacraft_doc::RawAttrs::from_pairs(attrs.iter().copied()),
        children: Vec::new(),
    };
    let points = ("draw:glue-points", "10800 0 0 10800 10800 21600 21600 10800");
    assert_eq!(listed_glue_points(&geometry(&[points, ("draw:extrusion", "true")])), 4, "an extrusion is read whole");
    assert_eq!(listed_glue_points(&geometry(&[points, ("draw:text-path", "true")])), 0, "a fontwork");
    assert_eq!(listed_glue_points(&geometry(&[points, ("x:text-path", "true")])), 0, "by the local name, as the glue points are told");
    assert_eq!(listed_glue_points(&geometry(&[points, ("svg:viewBox", "0 0 0 21600")])), 0, "a view box with no width");
    assert_eq!(listed_glue_points(&geometry(&[points, ("svg:viewBox", "0 0 21600 -1")])), 0, "a view box with no height");
    assert_eq!(listed_glue_points(&geometry(&[points, ("draw:extrusion", "false")])), 4, "an extrusion switched off");
    assert_eq!(listed_glue_points(&geometry(&[points, ("draw:extrusion", "1")])), 4, "the reader reads `true` and `false` only");
    assert_eq!(listed_glue_points(&geometry(&[points, ("svg:viewBox", "0 0 21600 21600")])), 4, "a view box that maps onto the frame");
    assert_eq!(
        listed_glue_points(&geometry(&[points, ("svg:viewBox", "not a box")])),
        4,
        "an unreadable view box is the default box, and the points are read"
    );
}

/// A kept image's link is a link out of the package when it is a path in the package that names no entry, by the book of the save's names; any other link, and a name the
/// book holds, are as they were.
#[test]
fn a_kept_images_link_is_made_a_link_out_of_the_package_only_when_the_package_has_no_entry_of_that_name() {
    use super::super::picture::{PictureBook, out_of_the_package};
    assert_eq!(out_of_the_package("plan.svg").as_deref(), Some("../plan.svg"));
    assert_eq!(out_of_the_package("Pictures/p1.svg").as_deref(), Some("../Pictures/p1.svg"));
    assert_eq!(out_of_the_package("./plan.svg").as_deref(), Some("../plan.svg"), "a leading ./ is the package's own folder");
    for outside in [
        "",
        "../plan.svg",
        "/tmp/plan.svg",
        "#Page 2",
        "http://example.org/plan.svg",
        "file:///tmp/plan.svg",
        "ObjectReplacements/Object 1",
        "./ObjectReplacements/Object 1",
    ] {
        assert_eq!(out_of_the_package(outside), None, "{outside:?} is no path in the package");
    }
    let book = PictureBook::default();
    assert!(
        book.holds_name("../plan.svg") && book.holds_name("http://example.org/a.png") && book.holds_name(""),
        "a link that is no path in the package is held"
    );
    assert!(!book.holds_name("plan.svg") && !book.holds_name("Pictures/p1.svg"), "an empty book holds no name");
}
