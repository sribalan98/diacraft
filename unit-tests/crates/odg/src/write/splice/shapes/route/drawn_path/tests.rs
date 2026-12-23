use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::super::Seg;
use super::{draws_no_line, in_model, one_path, path_reads_back};
use crate::read::Affine;

/// A row of the type `kind` with the cells `cells`, each a number or a constructor.
fn row(kind: &str, cells: &[(&str, &str)]) -> Arc<Row> {
    let mut row = Row { row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, text) in cells {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(text)));
    }
    Arc::new(row)
}

/// A `Geometry` section of `rows`, with the flags `flags` set to 1.
fn section(ix: u32, flags: &[&str], rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(ix));
    for name in flags {
        section.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")));
    }
    for row in rows {
        section.rows.push(row);
    }
    Arc::new(section)
}

/// A connector that runs from (4, 5) to (6, 8) in an upright frame 2 wide and 3 high.
fn sheet(sections: Vec<Arc<Section>>) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in [
        ("PinX", 5.0),
        ("PinY", 6.5),
        ("Width", 2.0),
        ("Height", 3.0),
        ("LocPinX", 1.0),
        ("LocPinY", 1.5),
        ("BeginX", 4.0),
        ("BeginY", 5.0),
        ("EndX", 6.0),
        ("EndY", 8.0),
    ] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
    }
    for section in sections {
        sheet.sections.push(section);
    }
    sheet
}

fn path(sections: Vec<Arc<Section>>) -> Option<Vec<Seg>> {
    let mut steps = 0;
    one_path(&sheet(sections), &Affine::IDENTITY, &mut steps)
}

fn start() -> Arc<Row> {
    row("MoveTo", &[("X", "0"), ("Y", "0")])
}

/// Where the segments of a path end.
fn ends(path: &[Seg]) -> Vec<(f64, f64)> {
    path.iter()
        .map(|seg| match *seg {
            Seg::Move(p) | Seg::Line(p) | Seg::Curve(_, _, p) => ((p.0 * 1e6).round() / 1e6, (p.1 * 1e6).round() / 1e6),
        })
        .collect()
}

#[test]
fn each_kind_of_row_is_the_line_it_draws_on_the_page() {
    let cases: Vec<(Arc<Row>, bool)> = vec![
        (row("LineTo", &[("X", "2"), ("Y", "3")]), false),
        (row("RelLineTo", &[("X", "1"), ("Y", "1")]), false),
        (row("PolylineTo", &[("X", "2"), ("Y", "3"), ("A", "POLYLINE(1,1,1,0,1,3)")]), false),
        (row("ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")]), true),
        (row("EllipticalArcTo", &[("X", "2"), ("Y", "3"), ("A", "1.5"), ("B", "0.5"), ("C", "0"), ("D", "1")]), true),
        (row("RelEllipticalArcTo", &[("X", "1"), ("Y", "1"), ("A", "0.75"), ("B", "0.2"), ("C", "0"), ("D", "1")]), true),
        (row("RelCubBezTo", &[("X", "1"), ("Y", "1"), ("A", "0.5"), ("B", "0"), ("C", "0.5"), ("D", "1")]), true),
        (row("RelQuadBezTo", &[("X", "1"), ("Y", "1"), ("A", "1"), ("B", "0")]), true),
        (
            row("NURBSTo", &[("X", "2"), ("Y", "3"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", "NURBS(1,3,0,0,0.5,0,0,1,0.5,1,0,1)")]),
            true,
        ),
    ];
    for (last, curved) in cases {
        let kind = last.row_type.clone().unwrap();
        let path = path(vec![section(0, &[], vec![start(), last])]).unwrap_or_else(|| panic!("{kind}: a path"));
        let ends = ends(&path);
        assert_eq!((ends.first(), ends.last()), (Some(&(4.0, 5.0)), Some(&(6.0, 8.0))), "{kind}: {path:?}");
        assert!(matches!(path.first(), Some(Seg::Move(_))) && path.iter().skip(1).all(|s| !matches!(s, Seg::Move(_))), "{kind}: {path:?}");
        assert_eq!(path.iter().any(|s| matches!(s, Seg::Curve(..))), curved, "{kind}: {path:?}");
    }
    let bends = path(vec![section(0, &[], vec![start(), row("PolylineTo", &[("X", "2"), ("Y", "3"), ("A", "POLYLINE(1,1,1,0,1,3)")])])]).unwrap();
    assert_eq!(ends(&bends), [(4.0, 5.0), (5.0, 5.0), (5.0, 8.0), (6.0, 8.0)]);
}

#[test]
fn a_spline_and_a_quadratic_are_the_cubics_that_draw_them() {
    let spline = vec![
        start(),
        row("SplineStart", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "0"), ("C", "1"), ("D", "3")]),
        row("SplineKnot", &[("X", "1"), ("Y", "3"), ("A", "0")]),
        row("SplineKnot", &[("X", "2"), ("Y", "3"), ("A", "0")]),
    ];
    let path_of_it = path(vec![section(0, &[], spline)]).unwrap();
    assert_eq!((ends(&path_of_it).first(), ends(&path_of_it).last()), (Some(&(4.0, 5.0)), Some(&(6.0, 8.0))), "{path_of_it:?}");
    let quadratic = row("RelQuadBezTo", &[("X", "1"), ("Y", "1"), ("A", "1"), ("B", "0")]);
    let raised = path(vec![section(0, &[], vec![start(), quadratic])]).unwrap();
    let [Seg::Move(_), Seg::Curve(c1, c2, _)] = raised[..] else { panic!("{raised:?}") };
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    assert!(near(c1, (4.0 + 4.0 / 3.0, 5.0)) && near(c2, (6.0, 6.0)), "{raised:?}");
}

#[test]
fn sections_that_meet_are_one_line_and_sections_that_do_not_are_none() {
    let line = |x: &str, y: &str| row("LineTo", &[("X", x), ("Y", y)]);
    let moved = |x: &str, y: &str| row("MoveTo", &[("X", x), ("Y", y)]);
    let first = || section(0, &[], vec![start(), line("1", "1")]);
    let met = path(vec![first(), section(1, &[], vec![moved("1", "1"), line("2", "3")])]).unwrap();
    assert_eq!(ends(&met), [(4.0, 5.0), (5.0, 6.0), (6.0, 8.0)]);
    assert_eq!(path(vec![first(), section(1, &[], vec![moved("1.5", "1"), line("2", "3")])]), None, "a gap between two sections");
    assert_eq!(path(vec![section(0, &[], vec![start(), line("1", "1"), moved("1.5", "1"), line("2", "3")])]), None, "a gap in one section");
    let trailing = path(vec![section(0, &[], vec![start(), line("2", "3"), moved("0", "0")])]).unwrap();
    assert_eq!(ends(&trailing), [(4.0, 5.0), (6.0, 8.0)], "a move after the line draws nothing");
    for flag in ["NoShow", "NoLine"] {
        let kept = path(vec![first(), section(1, &[flag], vec![moved("0", "3"), line("2", "0")])]).unwrap();
        assert_eq!(ends(&kept), [(4.0, 5.0), (5.0, 6.0)], "{flag}: the section draws no line");
        assert_eq!(path(vec![section(0, &[flag], vec![start(), line("2", "3")])]), None, "{flag}: nothing is drawn");
    }
    assert_eq!(path(Vec::new()), None, "no geometry");
}

#[test]
fn a_row_that_is_no_line_with_ends_and_a_cell_with_no_value_are_no_path() {
    let endless = row("InfiniteLine", &[("X", "0"), ("Y", "0"), ("A", "2"), ("B", "3")]);
    assert_eq!(path(vec![section(0, &[], vec![endless])]), None);
    assert_eq!(path(vec![section(0, &[], vec![start(), row("SomethingNew", &[("X", "2"), ("Y", "3")])])]), None);
    let mut broken = sheet(vec![section(0, &[], vec![start(), row("LineTo", &[("X", "2"), ("Y", "3")])])]);
    broken.cells.insert(CellName::new("Angle"), Cell::default());
    let mut steps = 0;
    assert_eq!(one_path(&broken, &Affine::IDENTITY, &mut steps), None);
    // A turn that is no number counts for 0, as the shape is drawn.
    broken.cells.insert(CellName::new("Angle"), Cell::constant(Value::from_text("Nothing")));
    let met = one_path(&broken, &Affine::IDENTITY, &mut steps).unwrap();
    assert_eq!(ends(&met), [(4.0, 5.0), (6.0, 8.0)]);
}

#[test]
fn a_path_past_the_bound_is_none_and_its_rows_are_counted() {
    let zigzag = |n: usize| {
        let mut rows = vec![start()];
        rows.extend((0..n).map(|i| row("LineTo", &[("X", if i % 2 == 0 { "1" } else { "0" }), ("Y", "1")])));
        sheet(vec![section(0, &[], rows)])
    };
    let mut steps = 0;
    assert!(one_path(&zigzag(500), &Affine::IDENTITY, &mut steps).is_some());
    assert_eq!(steps, 501);
    assert_eq!(one_path(&zigzag(10_001), &Affine::IDENTITY, &mut steps), None);
}

#[test]
fn a_connector_draws_no_line_when_none_of_its_sections_does() {
    let line = || row("LineTo", &[("X", "2"), ("Y", "3")]);
    for (sections, none) in [
        (vec![], true),
        (vec![section(0, &["NoShow"], vec![start(), line()]), section(1, &["NoLine"], vec![start(), line()])], true),
        (vec![section(0, &[], vec![start()])], true),
        (vec![section(0, &["NoShow"], vec![start(), line()]), section(1, &[], vec![start(), line()])], false),
        (vec![section(0, &[], vec![row("Ellipse", &[("X", "1"), ("Y", "1"), ("A", "2"), ("B", "1"), ("C", "1"), ("D", "2")])])], false),
    ] {
        assert_eq!(draws_no_line(&sheet(sections.clone())), none, "{sections:?}");
    }
}

#[test]
fn the_route_a_save_writes_into_a_file_is_an_arc_but_no_line_with_a_hop() {
    let arc = |x: &str, y: &str| row("ArcTo", &[("X", x), ("Y", y), ("A", "0.5")]);
    let line = |x: &str, y: &str| row("LineTo", &[("X", x), ("Y", y)]);
    let route = |rows: Vec<Arc<Row>>| in_model(&sheet(vec![section(0, &[], rows)]), &Affine::IDENTITY, &mut 0);
    let bent = route(vec![start(), arc("2", "3")]).unwrap();
    assert!(bent.iter().any(|s| matches!(s, Seg::Curve(..))) && ends(&bent).last() == Some(&(6.0, 8.0)), "{bent:?}");
    assert_eq!(route(vec![start(), line("0", "1"), arc("0", "1.2"), line("0", "3")]), None, "the file keeps the path of a line with a hop");
    assert!(route(vec![start(), line("0", "3"), line("2", "3")]).is_some());
}

/// **The reader makes the rows of a path again only for lines and cubics in the frame it makes itself**: any other route rides in DiaCraft's data beside its path.
#[test]
fn only_lines_and_cubics_in_the_frame_of_the_reader_are_read_back_from_the_path() {
    let line = || row("LineTo", &[("X", "2"), ("Y", "3")]);
    let curve = |e: &str| row("NURBSTo", &[("X", "2"), ("Y", "3"), ("A", "1"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", e)]);
    let reads_back = |rows: Vec<Arc<Row>>, of_the_reader: bool| {
        let mut sheet = sheet(vec![section(0, &[], rows)]);
        if of_the_reader {
            // A sheet with no pin is read in the frame along its ends.
            sheet.cells.remove(&CellName::new("PinX"));
        }
        assert!(in_model(&sheet, &Affine::IDENTITY, &mut 0).is_some());
        path_reads_back(&sheet, &Affine::IDENTITY)
    };
    assert!(reads_back(vec![start(), line()], true));
    assert!(reads_back(vec![start(), curve("NURBS(1,3,1,1,0.5,1,0,1,0.75,1,0,1)")], true));
    assert!(!reads_back(vec![start(), curve("NURBS(1,2,1,1,0.5,1,0,1)")], true), "a curve of the second degree is written as a cubic");
    assert!(!reads_back(vec![start(), row("ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")])], true), "an arc is written as cubics");
    assert!(!reads_back(vec![start(), line()], false), "rows in a frame of the connector's own");
}
