//! A connector whose geometry is not a route of lines (an arc, a rounded corner, a spline, rows in shares of the frame) has the one line it draws as the path of its
//! `draw:connector`, where the connector's own frame puts it on the page. One that draws more than one line has none, which the save says, and one that draws no line has a style with no
//! line. Its own rows ride in DiaCraft's data either way.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{Trip, page, rect, root_style};
use crate::run;
use crate::support::odg_build::content_of;
use diacraft_testkit::package::VsdxBuilder;

/// The ends of the connector of [`drawing`].
const ENDS: (Point, Point) = ((4.0, 5.0), (6.0, 8.0));

type Point = (f64, f64);

/// A connector glued to the shapes 1 and 2 of [`joined`], from `begin` to `end`, in the frame a VSDX file gives it: upright, as wide and as high as its run, which is less than nothing for one that
/// runs to the left or down.
fn connector((bx, by): Point, (ex, ey): Point, sections: &str) -> String {
    let (w, h) = (ex - bx, ey - by);
    let cell = |name: &str, value: f64, formula: &str| format!(r#"<Cell N="{name}" V="{value}" F="{formula}"/>"#);
    let frame = [
        cell("PinX", (bx + ex) / 2.0, "GUARD((BeginX+EndX)/2)"),
        cell("PinY", (by + ey) / 2.0, "GUARD((BeginY+EndY)/2)"),
        cell("Width", w, "GUARD(EndX-BeginX)"),
        cell("Height", h, "GUARD(EndY-BeginY)"),
        cell("LocPinX", w / 2.0, "GUARD(Width*0.5)"),
        cell("LocPinY", h / 2.0, "GUARD(Height*0.5)"),
        cell("Angle", 0.0, "GUARD(0DA)"),
        cell("FlipX", 0.0, "GUARD(FALSE)"),
        cell("FlipY", 0.0, "GUARD(FALSE)"),
        cell("BeginX", bx, "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"),
        cell("BeginY", by, "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"),
        cell("EndX", ex, "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"),
        cell("EndY", ey, "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"),
        cell("BegTrigger", 2.0, "_XFTRIGGER(Sheet.1!EventXFMod)"),
        cell("EndTrigger", 2.0, "_XFTRIGGER(Sheet.2!EventXFMod)"),
    ]
    .concat();
    format!(
        concat!(
            r#"<Shape ID="3" NameU="Dynamic connector" Name="Dynamic connector" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">"#,
            r#"{}<Cell N="ObjType" V="2"/><Cell N="ConFixedCode" V="3"/>{}</Shape>"#
        ),
        frame, sections
    )
}

/// The composed drawing of a page with two rectangles, one that ends at `begin` and one that begins at `end`, and the connector between them.
fn joined(begin: Point, end: Point, sections: &str) -> Vec<u8> {
    let connects = concat!(
        r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="PinX" ToPart="3"/>"#,
        r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>"#
    );
    let shapes = [rect(1, begin.0 - 1.0, begin.1), rect(2, end.0 + 1.0, end.1), connector(begin, end, sections)].concat();
    VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes).connects(connects)).build()
}

/// [`joined`] from (4, 5) to (6, 8).
fn drawing(sections: &str) -> Vec<u8> {
    joined(ENDS.0, ENDS.1, sections)
}

fn section(ix: u32, flags: &str, rows: &str) -> String {
    format!(r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="1"/>{flags}{rows}</Section>"#)
}

fn row(ix: u32, kind: &str, cells: &[(&str, &str)]) -> String {
    let cells: String = cells.iter().map(|(n, v)| format!(r#"<Cell N="{n}" V="{v}"/>"#)).collect();
    format!(r#"<Row T="{kind}" IX="{ix}">{cells}</Row>"#)
}

fn start() -> String {
    row(1, "MoveTo", &[("X", "0"), ("Y", "0")])
}

/// The start tag of the one `draw:connector` of the file.
fn connector_tag(bytes: &[u8]) -> String {
    let content = content_of(bytes);
    let at = content.find("<draw:connector").unwrap_or_else(|| panic!("a connector: {content}"));
    let tag = &content[at..];
    tag[..=tag.find('>').unwrap()].to_owned()
}

/// How many notes of the save speak of a connector with no path.
fn told(trip: &Trip) -> usize {
    let words: Vec<&str> = trip.said["warnings"].as_array().map(|w| w.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    words.iter().filter(|w| w.contains("connector 3") && w.contains("no path")).count()
}

/// **One line of any rows is the path of the file**: it begins and ends where the connector does on the page, in hundredths of a millimetre from its top left, and nothing is told.
#[test]
fn a_connector_of_one_line_of_any_rows_is_saved_with_its_path() {
    let nurbs = "NURBS(1,3,0,0,0.5,0,0,1,0.5,1,0,1)";
    // Inner points in inches of the frame.
    let bend = "NURBS(1,2,1,1,0.75,0.5,0,1)";
    let cases: Vec<(&str, String)> = vec![
        ("an arc", row(2, "ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")])),
        ("an elliptical arc", row(2, "EllipticalArcTo", &[("X", "2"), ("Y", "3"), ("A", "1.5"), ("B", "0.5"), ("C", "0"), ("D", "1")])),
        (
            "a rounded corner",
            [
                row(2, "LineTo", &[("X", "1.5"), ("Y", "0")]),
                row(3, "EllipticalArcTo", &[("X", "2"), ("Y", "0.5"), ("A", "1.853553"), ("B", "0.146447"), ("C", "0"), ("D", "1")]),
                row(4, "LineTo", &[("X", "2"), ("Y", "3")]),
            ]
            .concat(),
        ),
        ("a polyline row", row(2, "PolylineTo", &[("X", "2"), ("Y", "3"), ("A", "POLYLINE(1,1,1,0,1,3)")])),
        ("lines in shares", [row(2, "RelLineTo", &[("X", "0"), ("Y", "1")]), row(3, "RelLineTo", &[("X", "1"), ("Y", "1")])].concat()),
        ("a curve in shares", row(2, "RelCubBezTo", &[("X", "1"), ("Y", "1"), ("A", "0.5"), ("B", "0"), ("C", "0.5"), ("D", "1")])),
        ("a spline row", row(2, "NURBSTo", &[("X", "2"), ("Y", "3"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", nurbs)])),
        (
            "a spline of knots",
            [
                row(2, "SplineStart", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "0"), ("C", "1"), ("D", "3")]),
                row(3, "SplineKnot", &[("X", "1"), ("Y", "3"), ("A", "0")]),
                row(4, "SplineKnot", &[("X", "2"), ("Y", "3"), ("A", "0")]),
            ]
            .concat(),
        ),
        ("a spline row in shares", row(2, "NURBSTo", &spline("2", "3", "NURBS(1,3,0,0,0.5,0,0,1,0.5,1,0,1)"))),
        ("a spline row with one coordinate in shares", row(2, "NURBSTo", &spline("2", "3", "NURBS(1,3,0,1,0.5,0,0,1,0.5,3,0,1)"))),
        (
            "a spline row with three inner points",
            row(2, "NURBSTo", &spline("2", "3", "NURBS(3,2,1,1,0.5,0,0,1,1.5,1,0,1,2,2,1,1)")).replace(r#"N="A" V="0""#, r#"N="A" V="2""#),
        ),
        ("two spline rows", [row(2, "NURBSTo", &spline("1", "1.5", bend)), row(3, "NURBSTo", &spline("2", "3", bend))].concat()),
        ("a spline row and a line", [row(2, "NURBSTo", &spline("1", "1.5", bend)), line(3, "2", "3")].concat()),
        (
            "two arcs",
            [row(2, "ArcTo", &[("X", "1"), ("Y", "1.5"), ("A", "0.25")]), row(3, "ArcTo", &[("X", "2"), ("Y", "3"), ("A", "-0.25")])].concat(),
        ),
        ("an elliptical arc in shares", row(2, "RelEllipticalArcTo", &[("X", "1"), ("Y", "1"), ("A", "0.75"), ("B", "0.2"), ("C", "0"), ("D", "1")])),
    ];
    for (what, rows) in cases {
        let trip = Trip::of(&drawing(&section(0, "", &[start(), rows].concat())));
        let tag = connector_tag(&trip.bytes());
        assert!(tag.contains(r#"draw:start-shape="#) && tag.contains(r#"draw:end-shape="#), "{what}: glued at both ends: {tag}");
        assert!(tag.contains(r#"svg:d="M 10160 15240 "#), "{what}: the path begins at (4, 5) on a page 11 high: {tag}");
        assert_eq!(told(&trip), 0, "{what}: {}", trip.said["warnings"]);
        trip.same();
    }
}

/// **A connector that draws more than one line is saved with no path**: its ends and its glue are in the file, the save says so once, and its rows come back.
#[test]
fn a_connector_of_several_lines_is_saved_without_a_path_and_told() {
    let cases: Vec<(&str, String)> = vec![
        ("a gap", section(0, "", &[start(), line(2, "1", "1"), moved(3, "1.5", "1"), line(4, "2", "3")].concat())),
        (
            "two sections",
            [section(0, "", &[start(), line(2, "2", "3")].concat()), section(1, "", &[moved(1, "0", "3"), line(2, "2", "0")].concat())].concat(),
        ),
        (
            "an arc and two lines",
            [
                section(0, "", &[start(), row(2, "ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")])].concat()),
                section(1, "", &[moved(1, "0", "1"), line(2, "2", "1")].concat()),
                section(2, "", &[moved(1, "0", "2"), line(2, "2", "2")].concat()),
            ]
            .concat(),
        ),
    ];
    for (what, sections) in cases {
        let trip = Trip::of(&drawing(&sections));
        let tag = connector_tag(&trip.bytes());
        assert!(tag.contains(r#"draw:start-shape="#) && tag.contains(r#"draw:end-shape="#), "{what}: glued at both ends: {tag}");
        assert!(!tag.contains("svg:d="), "{what}: {tag}");
        assert_eq!(told(&trip), 1, "{what}: {}", trip.said["warnings"]);
        trip.same();
    }
}

/// **A connector that draws nothing is saved with a style that has no line**, so that another program draws nothing either: nothing is told, and the pattern of its line comes back.
#[test]
fn a_connector_that_draws_nothing_is_saved_with_no_line() {
    let arc = row(2, "ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")]);
    let cases: Vec<(&str, String)> = vec![
        ("no geometry", String::new()),
        ("its own dashes and no geometry", r#"<Cell N="LinePattern" V="2"/>"#.to_owned()),
        ("a hidden line", section(0, r#"<Cell N="NoShow" V="1"/>"#, &[start(), arc.clone()].concat())),
        ("an outline with no line", section(0, r#"<Cell N="NoLine" V="1"/>"#, &[start(), arc].concat())),
        ("a move alone", section(0, "", &start())),
    ];
    for (what, sections) in cases {
        let trip = Trip::of(&drawing(&sections));
        let tag = connector_tag(&trip.bytes());
        assert!(tag.contains(r#"draw:start-shape="#) && tag.contains(r#"draw:end-shape="#), "{what}: glued at both ends: {tag}");
        assert!(!tag.contains("svg:d="), "{what}: {tag}");
        assert!(style_of(&trip.bytes(), &tag).contains(r#"draw:stroke="none""#), "{what}: {}", style_of(&trip.bytes(), &tag));
        assert_eq!(told(&trip), 0, "{what}: {}", trip.said["warnings"]);
        trip.same();
    }
}

/// **The path of a connector is where its own frame puts it on the page**, upright or not and whichever way it runs, and a section that is not shown is no part of it.
#[test]
fn the_path_of_a_connector_is_where_its_own_frame_puts_it() {
    let elbow = |(bx, by): Point, (ex, ey): Point| {
        let (w, h) = (format!("{}", ex - bx), format!("{}", ey - by));
        [start(), line(2, "0", &h), line(3, &w, &h)].concat()
    };
    for (what, begin, end, path) in [
        ("up to the right", (4.0, 5.0), (6.0, 8.0), "M 10160 15240 v -7620 h 5080"),
        ("down to the right", (3.0, 8.0), (5.5, 5.0), "M 7620 7620 v 7620 h 6350"),
        ("down to the left", (6.0, 8.0), (4.0, 5.0), "M 15240 7620 v 7620 h -5080"),
        ("up to the left", (6.0, 5.0), (4.0, 8.0), "M 15240 15240 v -7620 h -5080"),
    ] {
        let trip = Trip::of(&joined(begin, end, &section(0, "", &elbow(begin, end))));
        let tag = connector_tag(&trip.bytes());
        assert!(tag.contains(&format!(r#"svg:d="{path}""#)), "{what}: {tag}");
        trip.same();
    }
    let shown = [start(), line(2, "0", "3"), line(3, "2", "3")].concat();
    let hidden = |ix: u32| section(ix, r#"<Cell N="NoShow" V="1"/>"#, &[start(), line(2, "2", "3")].concat());
    for (what, sections) in [
        ("the first section is hidden", [hidden(0), section(1, "", &shown)].concat()),
        ("the second section is hidden", [section(0, "", &shown), hidden(1)].concat()),
    ] {
        let trip = Trip::of(&drawing(&sections));
        let tag = connector_tag(&trip.bytes());
        assert!(tag.contains(r#"svg:d="M 10160 15240 v -7620 h 5080""#), "{what}: {tag}");
        assert_eq!(told(&trip), 0, "{what}: {}", trip.said["warnings"]);
        trip.same();
    }
}

/// **A shape that a connector is glued to is moved in the file opened again**: the connector follows it as it does in the drawing that was never saved, and the path written then begins and ends where the
/// connector does.
#[test]
fn a_connector_follows_a_moved_shape_after_the_file_is_opened_again() {
    let relative = [start(), row(2, "RelLineTo", &[("X", "0"), ("Y", "1")]), row(3, "RelLineTo", &[("X", "1"), ("Y", "1")])].concat();
    let arc = [start(), row(2, "ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")])].concat();
    let elbow = [start(), line(2, "0", "3"), line(3, "2", "3")].concat();
    for (what, rows) in [("rows in shares", relative), ("an arc", arc), ("an elbow", elbow)] {
        let bytes = drawing(&section(0, "", &rows));
        let trip = Trip::of(&bytes);
        let mut never_saved = trip.first();
        let mut opened = trip.open();
        for s in [&mut never_saved, &mut opened] {
            run(s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.5 }));
        }
        let (want, got) = (frame_of(&never_saved), frame_of(&opened));
        assert!(want.iter().zip(&got).all(|(a, b)| (a - b).abs() < 1e-6), "{what}: {want:?} against {got:?}");
        run(&mut opened, "file.save", json!({}));
        let tag = connector_tag(&trip.bytes());
        let (from, to) = path_ends(&tag);
        let end = |x: &str, y: &str| (hundredths(&tag, x), hundredths(&tag, y));
        let near = |a: Point, b: Point| (a.0 - b.0).abs() <= 1.0 && (a.1 - b.1).abs() <= 1.0;
        assert!(near(from, end("svg:x1", "svg:y1")) && near(to, end("svg:x2", "svg:y2")), "{what}: {tag}");
    }
}

/// **A connector whose end another program moved is the path of the file**: its rows are along its new ends, its glue stays, and the file is saved again with that path. One the program only saved keeps the
/// frame and the rows of the drawing.
#[test]
fn a_connector_another_program_moved_is_drawn_by_the_path_of_the_file() {
    let trip = Trip::of(&drawing(&section(0, "", &[start(), line(2, "0", "3"), line(3, "2", "3")].concat())));
    let content = content_of(&trip.bytes());
    let tag = connector_tag(&trip.bytes());
    assert!(tag.contains(r#"svg:x2="15.24cm""#) && tag.contains(r#"svg:d="M 10160 15240 v -7620 h 5080""#), "{tag}");
    let read = |tag_now: &str| {
        let mut s = crate::support::native_common::pinned();
        let path = trip.beside("moved.odg");
        std::fs::write(&path, trip.package_with("content.xml", content.replacen(&tag, tag_now, 1))).unwrap();
        run(&mut s, "file.open", json!({ "path": path }));
        s
    };
    assert_eq!(frame_of(&read(&tag)), frame_of(&trip.first()), "only saved");
    let moved = tag.replace(r#"svg:x2="15.24cm""#, r#"svg:x2="17.78cm""#).replace("h 5080", "h 7620");
    let mut s = read(&moved);
    let near = |got: &[f64], want: &[f64]| got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3);
    let length = 3.0_f64.hypot(3.0);
    let along = [5.5, 6.5, length, 0.0, length / 2.0, 0.0, std::f64::consts::FRAC_PI_4, 4.0, 5.0, 7.0, 8.0];
    assert!(near(&frame_of(&s), &along), "{:?}", frame_of(&s));
    let rows = |s: &Session| -> Vec<f64> {
        let doc = s.document().unwrap();
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == 3).unwrap().clone();
        let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap().clone();
        let number = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap();
        section.rows.iter().flat_map(|row| [number(row, "X"), number(row, "Y")]).collect()
    };
    assert!(near(&rows(&s), &[0.0, 0.0, length / 2.0, length / 2.0, length, 0.0]), "{:?}", rows(&s));
    assert_eq!(s.document().unwrap().pages.get(0).unwrap().connects.len(), 2, "the glue stays");
    run(&mut s, "shape.format", json!({ "ids": [3], "line": "#123456" }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
}

/// The cells of a `NURBSTo` row that ends at (`x`, `y`), with the curve `nurbs`.
fn spline<'a>(x: &'a str, y: &'a str, nurbs: &'a str) -> [(&'static str, &'a str); 7] {
    [("X", x), ("Y", y), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", nurbs)]
}

fn line(ix: u32, x: &str, y: &str) -> String {
    row(ix, "LineTo", &[("X", x), ("Y", y)])
}

fn moved(ix: u32, x: &str, y: &str) -> String {
    row(ix, "MoveTo", &[("X", x), ("Y", y)])
}

/// The cells of the frame and the ends of the connector (the shape 3).
fn frame_of(s: &Session) -> Vec<f64> {
    let doc = s.document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == 3).unwrap().clone();
    let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
    ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "BeginX", "BeginY", "EndX", "EndY"].map(number).to_vec()
}

/// The value of the attribute `name` of a start tag.
fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    let at = tag.find(&format!(r#" {name}=""#)).unwrap_or_else(|| panic!("{name}: {tag}")) + name.len() + 3;
    tag[at..].split('"').next().unwrap()
}

/// A length of a start tag in centimetres, in hundredths of a millimetre.
fn hundredths(tag: &str, name: &str) -> f64 {
    attr(tag, name).strip_suffix("cm").unwrap_or_else(|| panic!("{name}: {tag}")).parse::<f64>().unwrap() * 1000.0
}

/// Where the path of a connector begins and ends: an `M`, then relative `h`, `v`, `l` and `c` commands.
fn path_ends(tag: &str) -> (Point, Point) {
    let mut words = attr(tag, "svg:d").split(' ');
    assert_eq!(words.next(), Some("M"), "{tag}");
    let number = |words: &mut std::str::Split<'_, char>| words.next().unwrap().parse::<f64>().unwrap();
    let from = (number(&mut words), number(&mut words));
    let mut at = from;
    while let Some(command) = words.next() {
        let count = match command {
            "h" | "v" => 1,
            "l" => 2,
            "c" => 6,
            other => panic!("{other}: {tag}"),
        };
        let numbers: Vec<f64> = (0..count).map(|_| number(&mut words)).collect();
        match command {
            "h" => at.0 += numbers[0],
            "v" => at.1 += numbers[0],
            _ => at = (at.0 + numbers[count - 2], at.1 + numbers[count - 1]),
        }
    }
    (from, at)
}

/// The graphic style that the element with the start tag `tag` names.
fn style_of(bytes: &[u8], tag: &str) -> String {
    let content = content_of(bytes);
    let at = content.find(&format!(r#"<style:style style:name="{}""#, attr(tag, "draw:style-name"))).expect("the connector's style");
    content[at..].split("</style:style>").next().unwrap().to_owned()
}
